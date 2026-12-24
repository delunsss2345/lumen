use lumen::{bytecode::Tier, Completion, Engine};

#[test]
fn eval_function_updates_an_existing_binding_without_recreating_it() {
    let source = r#"
        function mapped(x) {
            try { throw 3; } catch (x) {
                eval("function x() { return x; }");
                if (x !== 3) return false;
            }
            return x === arguments[0] && x() === 3 && !delete x;
        }
        function local() {
            var x;
            eval("function x() { return 2; }");
            return x() === 2 && !delete x;
        }
        function fresh() {
            eval("function x() { return 2; }");
            return x() === 2 && delete x && typeof x === "undefined";
        }
        function evalVar() {
            eval("var x = 1;");
            eval("function x() { return 2; }");
            return x() === 2 && delete x && typeof x === "undefined";
        }
        [mapped(1), local(), fresh(), evalVar()].join(",");
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).expect("parse") {
            Completion::Value(v) => assert_eq!(v, "true,true,true,true", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

use lumen::{bytecode::Tier, Completion, Engine};

#[test]
fn direct_eval_in_static_blocks_inherits_arguments_restriction() {
    let source = r#"
        let ran = 0, later, inner, indirect;
        class C {
            static {
                later = (s) => eval(s);
                inner = function (a) { return eval("arguments[0]"); };
                indirect = (0, eval)("typeof arguments");
            }
        }
        let errors = [];
        for (const expression of ["arguments", "() => arguments", "({arguments})", "({[arguments]: 0})", "`${arguments}`", "let {x = arguments} = {}"]) {
            try { later("ran++; " + expression); } catch (e) { errors.push(e.name); }
        }
        let direct;
        try { class D { static { eval("arguments"); } } } catch (e) { direct = e.name; }
        [direct, errors.join("/"), ran, inner(42), indirect, later("({ arguments: 7 }).arguments"), later("(function (x = arguments.length) {return x})()")].join(",");
    "#;
    let expected = "SyntaxError,SyntaxError/SyntaxError/SyntaxError/SyntaxError/SyntaxError/SyntaxError,0,42,undefined,7,0";
    let mut results = Vec::new();
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        let observed = match engine.eval(source, false).unwrap() {
            Completion::Value(v) => v,
            Completion::Throw { name, message } => format!("{name}: {message}"),
        };
        results.push((tier, observed));
    }
    assert!(results.iter().all(|(_, v)| v == expected), "{results:?}");
}

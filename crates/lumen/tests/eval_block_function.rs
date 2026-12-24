use lumen::{bytecode::Tier, Completion, Engine};

fn check(source: &str, expected: &str) {
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).expect("parse") {
            Completion::Value(v) => assert_eq!(v, expected, "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

#[test]
fn global_lexical_blocks_only_the_optional_promotion() {
    check(
        r#"let x = 1;
           let result = eval("{function x() {return 2;} x();}");
           [result, x, Object.hasOwn(globalThis, "x")].join(",");"#,
        "2,1,false",
    );
}

#[test]
fn nearest_lexical_blocks_promotion_but_not_the_block_binding() {
    check(
        r#"(function () {
              let x = 1;
              let first = eval("{function x(){return 2;} x();}");
              { const y = 3;
                let second = eval("{function y(){return 4;} y();}");
                return [first, x, second, y].join(",");
              }
           })()"#,
        "2,1,4,3",
    );
}

#[test]
fn actual_var_or_function_still_rejects_before_execution() {
    check(
        r#"(function () {
              let x = 1, ran = false;
              let errors = [];
              for (const code of ["var x;", "function x(){}"]) {
                  try { eval("ran=true; {function x(){}};" + code); }
                  catch (e) { errors.push(e.name); }
              }
              return [ran, x, ...errors].join(",");
           })()"#,
        "false,1,SyntaxError,SyntaxError",
    );
}

#[test]
fn optional_promotion_still_initializes_eligible_variable() {
    check(
        r#"(function () {
               let blocked = 1;
               eval("{function blocked(){return 2;} function eligible(){return 3;}}");
               return [blocked, eligible()].join(",");
           })()"#,
        "1,3",
    );
}

#[test]
fn nonextensible_global_blocks_only_the_optional_promotion() {
    check(
        r#"Object.preventExtensions(globalThis);
           let result = eval("{function absent(){return 1;} absent();}");
           [result, typeof absent].join(",")"#,
        "1,undefined",
    );
}

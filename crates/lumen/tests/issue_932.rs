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
fn implicit_arguments_changes_only_when_declaration_runs() {
    check(
        r#"
        function f(x, enter) {
            const old = arguments;
            const before = Object.prototype.toString.call(arguments);
            let lexical;
            if (enter) {
                lexical = arguments();
                function arguments() { return 7; }
            }
            x = 9;
            return [before, lexical, typeof arguments, old[0],
                    old === arguments, delete arguments].join(",");
        }
        [f(1, true), f(1, false)].join("|")
        "#,
        "[object Arguments],7,function,9,false,false|[object Arguments],,object,9,true,false",
    );
}

#[test]
fn non_simple_parameters_preserve_original_arguments() {
    check(
        r#"
        function defaulted(x = 2, read = () => arguments) {
            const old = arguments;
            { function arguments() { return x; } }
            x = 9;
            return [old === read(), old === arguments, arguments(), old[0]].join(",");
        }
        function rest(...xs) {
            const old = arguments;
            { function arguments() { return xs[0]; } }
            xs[0] = 8;
            return [typeof arguments, arguments(), old[0]].join(",");
        }
        [defaulted(4), rest(3)].join("|")
        "#,
        "true,false,9,4|function,8,3",
    );
}

#[test]
fn explicit_formal_and_lexical_arguments_still_block_promotion() {
    check(
        r#"
        function named(arguments) {
            let value;
            { value = arguments(); function arguments() { return 7; } }
            return [value, arguments].join(",");
        }
        function destructured({arguments}) {
            { function arguments() {} }
            return arguments;
        }
        function lexical() {
            const arguments = 10;
            { function arguments() {} }
            return arguments;
        }
        let strictError;
        try { eval("(function(){'use strict';{function arguments(){}}})"); }
        catch(e) { strictError = e.name; }
        [named(3), destructured({arguments:5}), lexical(), strictError].join("|")
        "#,
        "7,3|5|10|SyntaxError",
    );
}

#[test]
fn switch_and_eval_call_keep_annex_b_assignment() {
    check(
        r#"
        function f(which) {
            eval("42");
            switch (which) {
                case 0: function arguments() { return 7; } break;
                default: break;
            }
            return typeof arguments === "function" ? arguments() : typeof arguments;
        }
        [f(0), f(1)].join(",")
        "#,
        "7,object",
    );
}

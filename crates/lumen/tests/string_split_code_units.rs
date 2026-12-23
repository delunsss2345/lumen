use lumen::{bytecode::Tier, Completion, Engine};

fn check(source: &str) {
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).unwrap() {
            Completion::Value(v) => assert_eq!(v, "true", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

#[test]
fn splits_at_utf16_boundaries() {
    check(
        r#"
        function same(parts, expected) {
            return parts.length === expected.length && parts.every((p, i) => p === expected[i]);
        }
        const hi = "\uD83D", lo = "\uDE00";
        same("😀".split(hi), ["", lo]) &&
        same("😀".split(lo), [hi, ""]) &&
        same("😀x😀".split(lo + "x" + hi), [hi, lo]) &&
        same("😀😀".split(hi, 2), ["", lo]) &&
        same("a😀😀b".split("😀"), ["a", "", "b"]) &&
        same(String.raw({raw: [hi, lo]}, "").split("😀"), ["", ""]) &&
        same("aéé".split("é"), ["a", "", ""]) &&
        same("x\u{10FFFF}y".split("\u{10FFFF}"), ["x", "y"]) &&
        same("\u{10FFFF}".split("\uDFFF"), ["\uDBFF", ""]) &&
        same((hi + "x").split(hi), ["", "x"]) &&
        same("😀".split(""), [hi, lo]) &&
        same("😀".split(hi, 0), [])
        "#,
    );
}

#[test]
fn split_protocol_and_limit_are_observable() {
    check(
        r#"
        let log = "";
        const sep = { toString() { log += "s"; return "\uD83D"; } };
        const limit = { valueOf() { log += "l"; return 0; } };
        const result = "😀".split(sep, limit);
        const custom = { [Symbol.split](s, n) { return s === "😀" && n === limit; } };
        result.length === 0 && log === "ls" && "😀".split(custom, limit) && log === "ls"
        "#,
    );
}

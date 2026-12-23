use lumen::{bytecode::Tier, Completion, Engine};

#[test]
fn raw_joins_code_units_across_raw_segments_and_substitutions() {
    let source = r#"
        function equal(actual, expected, context) {
            if (actual !== expected) throw Error(context);
        }
        const high = "\uD83D", low = "\uDE00", face = "\u{1F600}";
        const segments = Array(15).fill("a");
        segments.push(high, low, "b");
        equal(String.raw({raw: segments}), "a".repeat(15) + face + "b", "adjacent raw segments");
        equal(String.raw({raw: [high, ""]}, low), face, "raw-to-substitution");
        equal(String.raw({raw: ["", low]}, high), face, "substitution-to-raw");
        equal(String.raw({raw: [high, "", low]}, "", ""), face, "empty pieces");
        equal(String.raw({raw: [low, high]}), low + high, "unpaired halves");
        equal(String.raw({raw: ["\uDBFE", "\uDC00"]}), "\u{10F800}", "private-use scalar");

        const events = [];
        function piece(name, value) {
            return { toString() { events.push(name); return value; } };
        }
        const raw = {
            get length() { events.push("length"); return 2; },
            get 0() { events.push("get0"); return piece("raw0", high); },
            get 1() { events.push("get1"); return piece("raw1", "!"); }
        };
        equal(String.raw({raw}, piece("sub", low), piece("extra", "no")), face + "!", "ordered join");
        equal(events.join(","), "length,get0,raw0,sub,get1,raw1", "coercion order");
        "passed";
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).unwrap() {
            Completion::Value(value) => assert_eq!(value, "passed", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

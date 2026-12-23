use lumen::{bytecode::Tier, Completion, Engine};

#[test]
fn bound_has_instance_delegates_to_the_target_hook() {
    let source = r#"
        function Target() {}
        const bound = Target.bind(null);
        let trace = '';
        Object.defineProperty(Target, Symbol.hasInstance, {
            get() {
                if (this !== Target) throw Error('getter receiver');
                bound.lookups = (bound.lookups || 0) + 1;
                trace += 'g';
                return function(value) {
                    if (this !== Target) throw Error('method receiver');
                    trace += value;
                    return value === 3 ? 'yes' : '';
                };
            }
        });
        [bound[Symbol.hasInstance](3), 4 instanceof bound, trace, bound.lookups].join(',')
    "#;
    assert_all_tiers(source, "true,false,g3g4,2");
}

#[test]
fn bound_instanceof_does_not_cache_the_wrappers_prototype() {
    let source = r#"
        function Target() {}
        const bound = Target.bind(null);
        const nested = bound.bind(null);
        const obj = new Target();
        const other = {};
        function has(x, f) { return x instanceof f; }
        const ordinary = [has(obj, nested), has(other, nested), has(1, nested)];
        bound.prototype = {};
        let calls = 0, matches = 0;
        Object.defineProperty(Target, Symbol.hasInstance, {
            value(v) { calls++; return v === other; }
        });
        for (let i = 0; i < 40; i++) if (has(other, bound)) matches++;
        [...ordinary, matches, calls].join(',')
    "#;
    assert_all_tiers(source, "true,false,false,40,40");
}

fn assert_all_tiers(source: &str, expected: &str) {
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).unwrap() {
            Completion::Value(result) => assert_eq!(result, expected, "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

use lumen::{bytecode::Tier, Completion, Engine};

#[test]
fn sloppy_function_keys_and_inherited_typed_indices() {
    let script = r#"
        function f() {}
        Object.defineProperty(f, 'x', {value:1});
        const expected = 'length,name,arguments,caller,prototype,x';
        if (Object.getOwnPropertyNames(f).join() !== expected ||
            Reflect.ownKeys(f).join() !== expected) throw Error('function keys');
        function strict() { 'use strict'; }
        for (const key of ['arguments','caller']) {
            if (!Object.hasOwn(f, key) || Object.hasOwn(strict,key) || Object.hasOwn(()=>{},key))
                throw Error(key);
            const d = Object.getOwnPropertyDescriptor(f, key);
            if (d.value !== null || d.writable || d.configurable || d.enumerable) throw Error('descriptor');
        }
        const t = new Uint8Array(1);
        const src = {length:2};
        Object.setPrototypeOf(src,t);
        const it = Array.prototype.values.call(src);
        t[0] = 42;
        const a = it.next(), b = it.next();
        if (a.done || a.value !== 42 || b.done || b.value !== undefined || !it.next().done)
            throw Error('typed array prototype');
        'ok'
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(script, false).unwrap() {
            Completion::Value(value) => assert_eq!(value, "ok"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

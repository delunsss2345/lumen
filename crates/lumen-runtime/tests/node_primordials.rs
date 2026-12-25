use lumen_runtime::{Completion, Runtime};

#[test]
fn bootstrap_references_survive_userland_mutations() {
    let source = r#"
        const assert = require('node:assert/strict');
        const { inspect } = require('node:util');
        if ('primordials' in globalThis || require('node:module').builtinModules.includes('primordials'))
            throw Error('leaked primordials');
        const poison = () => { throw Error('unexpected mutable builtin'); };
        const originalIs = Object.is, originalHas = Object.prototype.hasOwnProperty;
        const get = Map.prototype.get, set = Map.prototype.set;
        const label = Symbol.prototype.toString;
        try {
            Object.is = () => true;
            Object.prototype.hasOwnProperty = poison;
            Map.prototype.get = Map.prototype.set = poison;
            Symbol.prototype.toString = poison;
            let rejected = false;
            try { assert.strictEqual(1, 2); } catch (e) { rejected = e.code === 'ERR_ASSERTION'; }
            if (!rejected) throw Error('strictEqual delegated to patched Object.is');
            assert.deepStrictEqual({x:[1]}, {x:[1]});
            const text = inspect({[Symbol('key')]:1});
            if (text !== '{ Symbol(key): 1 }') throw Error('symbol label ' + text);
        } finally {
            Object.is = originalIs;
            Object.prototype.hasOwnProperty = originalHas;
            Map.prototype.get = get;
            Map.prototype.set = set;
            Symbol.prototype.toString = label;
        }
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}

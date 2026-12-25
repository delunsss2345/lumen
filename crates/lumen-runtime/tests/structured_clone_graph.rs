use lumen_runtime::{Completion, Runtime};

#[test]
fn preserve_wrapper_brands_sparse_arrays_and_shared_objects() {
    let source = r#"
        const v8 = require('node:v8');
        for (const clone of [structuredClone, x => v8.deserialize(v8.serialize(x))]) {
            for (const value of [new Number(5), new Boolean(false), new String('ab'), Object(3n)]) {
                const copy = clone(value);
                if (copy === value || Object.prototype.toString.call(copy) !== Object.prototype.toString.call(value)
                    || copy.valueOf() !== value.valueOf() || Object.keys(copy).join() !== Object.keys(value).join())
                    throw Error('wrapper ' + String(value));
            }
            const a = [1,,3,,];
            a.tag = 'x';
            a.loop = a;
            const c = clone(a);
            if (c.length !== 4 || 1 in c || 3 in c || c.tag !== 'x' || c.loop !== c) throw Error('array');
            const date = new Date(0), re = /abc/g;
            const b = clone([date, date, re, re]);
            if (b[0] !== b[1] || b[2] !== b[3] || b[0] === date || b[2] === re) throw Error('reference');
        }
        for (const v of [new Proxy({}, {}), new WeakMap(), new WeakSet(), Object(Symbol())]) {
            try { structuredClone(v); throw Error('unexpected clone'); }
            catch (e) { if (e.name !== 'DataCloneError') throw e; }
        }
        const error = new Error('cycle');
        error.cause = error;
        const result = structuredClone(error);
        if (result.cause !== result || Object.keys(result).includes('cause')) throw Error('cause');
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}

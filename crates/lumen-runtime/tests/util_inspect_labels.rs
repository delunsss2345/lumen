use lumen_runtime::{Completion, Runtime};

#[test]
fn inspect_depth_and_symbol_labels() {
    let source = r#"
        const { inspect } = require('node:util');
        const check = (actual, expected) => {
            if (actual !== expected) throw Error(`expected ${expected}, got ${actual}`);
        };
        class Box { x = 1 }
        const box = new Box();
        check(inspect(box, {depth: -1}), '[Box]');
        Object.defineProperty(box, 'constructor', {get() { throw Error('unexpected getter'); }});
        check(inspect({box}, {depth: 0}), '{ box: [Box] }');
        check(inspect([1], {depth: -1}), '[Array]');
        const obj = {[Symbol('s')]: 1};
        Object.defineProperty(obj, Symbol('hidden'), {value: 2});
        check(inspect(obj), '{ Symbol(s): 1 }');
        check(inspect(obj, {showHidden: true}), '{ Symbol(s): 1, [Symbol(hidden)]: 2 }');
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}

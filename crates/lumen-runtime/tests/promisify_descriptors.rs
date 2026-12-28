use lumen_runtime::Runtime;

#[test]
fn promisify_descriptors() {
    let source = r#"
        import util from "node:util";
        function read(key, callback) { callback(null, key); }
        const token = Symbol("token");
        read[token] = 42;
        let reads = 0;
        Object.defineProperty(read, "info", { get() { reads++; return "file"; } });
        const wrapped = util.promisify(read);
        if (wrapped.name !== read.name || wrapped.length !== read.length) throw Error("function metadata");
        if (wrapped.prototype !== read.prototype || wrapped[token] !== 42) throw Error("missing properties");
        const info = Object.getOwnPropertyDescriptor(wrapped, "info");
        if (reads || !info || info.enumerable || info.configurable) throw Error("descriptor changed");
        if (wrapped.info !== "file" || reads !== 1) throw Error("getter not preserved");
        if (util.promisify(wrapped) !== wrapped) throw Error("wrapped twice");
    "#;
    Runtime::new()
        .eval_module(source, "promisify_descriptors.mjs")
        .unwrap();
}

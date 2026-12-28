use lumen_runtime::Runtime;

#[test]
fn events_listener_limits() {
    let source = r#"
        import E from "node:events";
        const emitter = new E();
        const other = new E().setMaxListeners(2);
        const saved = E.defaultMaxListeners;
        try {
            E.defaultMaxListeners = 7;
            for (const set of [
                n => { E.defaultMaxListeners = n; },
                n => emitter.setMaxListeners(n),
                n => E.setMaxListeners(n, emitter),
            ]) {
                for (const n of ["3", null, -1, NaN]) {
                    let error;
                    try { set(n); } catch (e) { error = e; }
                    const numeric = typeof n === "number";
                    if (!(error instanceof (numeric ? RangeError : TypeError))) throw Error("wrong listener error");
                    if (error.code !== (numeric ? "ERR_OUT_OF_RANGE" : "ERR_INVALID_ARG_TYPE")) throw error;
                    if (emitter.getMaxListeners() !== 7) throw Error("invalid limit was stored");
                }
            }
            E.setMaxListeners(0);
            if (emitter.getMaxListeners() !== 0 || other.getMaxListeners() !== 2) throw Error("limit inheritance");
        } finally {
            E.defaultMaxListeners = saved;
        }
    "#;
    Runtime::new()
        .eval_module(source, "events_listener_limits.mjs")
        .unwrap();
}

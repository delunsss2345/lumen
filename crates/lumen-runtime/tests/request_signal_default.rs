use lumen_runtime::Runtime;

#[test]
fn unsourced_requests_expose_distinct_stable_signals() {
    Runtime::new()
        .eval_module(
            r#"
            const url = "http://localhost/";
            const base = new Request(url);
            const requests = [
              base, new Request(url), new Request(url, { signal: null }),
              new Request(base), base.clone(),
            ];
            const signals = requests.map(r => r.signal);
            if (!signals.every((s, i) => s instanceof AbortSignal && s === requests[i].signal &&
                    !s.aborted && s.reason === undefined) || new Set(signals).size !== requests.length) {
              throw Error("expected one stable, un-aborted signal per Request");
            }

            const attr = Object.getOwnPropertyDescriptor(Request.prototype, "signal");
            if (!attr || !attr.enumerable || attr.set !== undefined || attr.get.call(base) !== signals[0]) {
              throw Error("signal should be a read-only prototype attribute");
            }
            const controller = new AbortController();
            const sourced = new Request(url, { signal: controller.signal });
            const detached = new Request(sourced, { signal: null });
            const fromCopy = new Request(sourced);
            const fromClone = sourced.clone();
            controller.abort("stop");
            if (!(detached.signal instanceof AbortSignal) || detached.signal.aborted ||
                fromCopy.signal.reason !== "stop" || fromClone.signal.reason !== "stop") {
              throw Error("signal inheritance or override regressed");
            }
            "#,
            "request_signal_default.mjs",
        )
        .unwrap();
}

#[test]
fn serve_handlers_can_subscribe_to_each_incoming_request() {
    Runtime::new()
        .eval_module(
            r#"
            let previous;
            const server = Bun.serve({
              hostname: "127.0.0.1", port: 0,
              fetch(req) {
                const signal = req.signal;
                signal.addEventListener("abort", () => {}, {once: true});
                if (signal === previous || signal !== req.signal || signal.aborted) {
                  throw Error("invalid incoming signal");
                }
                previous = signal;
                return new Response("subscribed");
              },
            });
            try {
              for (let i = 0; i < 2; i++) {
                const response = await fetch(server.url.href);
                const body = await response.text();
                if (response.status !== 200 || body !== "subscribed") {
                  throw Error("handler returned " + response.status + ": " + body);
                }
              }
            } finally { server.stop(true); }
            "#,
            "serve_request_signal.mjs",
        )
        .unwrap();
}

#[test]
fn cloning_uses_the_internal_signal_without_consulting_public_properties() {
    Runtime::new()
        .eval_module(
            r#"
            const controller = new AbortController();
            const req = new Request("http://localhost/", { signal: controller.signal });
            const descriptor = Object.getOwnPropertyDescriptor(Object.prototype, "signal");
            const throwing = { configurable: true, get() { throw Error("unexpected signal lookup"); } };
            Object.defineProperty(req, "signal", throwing);
            let clone;
            try {
              Object.defineProperty(Object.prototype, "signal", throwing);
              clone = req.clone();
            } finally {
              if (descriptor) Object.defineProperty(Object.prototype, "signal", descriptor);
              else delete Object.prototype.signal;
            }
            controller.abort("source");
            if (clone.signal.reason !== "source") throw Error("clone detached from source");
            "#,
            "request_clone_internal_signal.mjs",
        )
        .unwrap();
}

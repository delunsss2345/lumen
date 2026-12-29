use lumen_runtime::Runtime;

#[test]
fn invalid_response_chunks_do_not_commit_headers() {
    Runtime::new()
        .eval_module(
            include_str!("fixtures/http_rejected_chunk.mjs"),
            "http_rejected_chunk.mjs",
        )
        .unwrap();
}

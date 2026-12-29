import assert from "node:assert/strict";
import http from "node:http";

const badChunks = [
  [{}, "ERR_INVALID_ARG_TYPE"],
  [42, "ERR_INVALID_ARG_TYPE"],
  [new DataView(new ArrayBuffer(2)), "ERR_INVALID_ARG_TYPE"],
  [new Uint16Array([7]), "ERR_INVALID_ARG_TYPE"],
];

for (const method of ["write", "end"]) {
  const bad = method === "write"
    ? [...badChunks, [null, "ERR_STREAM_NULL_VALUES"], [undefined, "ERR_INVALID_ARG_TYPE"]]
    : badChunks;
  for (const [chunk, code] of bad) {
    const res = new http.ServerResponse({ method: "GET" });
    res.statusCode = 202;
    res.setHeader("X-State", "original");
    assert.throws(() => res[method](chunk), { code });
    assert.equal(res.headersSent, false, method + ": rejected chunk committed headers");
    assert.equal(res.statusCode, 202);
    assert.equal(res.getHeader("X-State"), "original");
    assert.equal(res.writableLength, 0);
    assert.equal(res.writableEnded, false);
    res.statusCode = 201;
    res.setHeader("X-State", "retry");
    res.end();
    assert.equal(res.headersSent, true);
  }
}

for (const end of [res => res.end(), res => res.end(null), res => res.end(() => {})]) {
  const res = new http.ServerResponse({ method: "GET" });
  end(res);
  assert.equal(res.headersSent, true);
}

const server = http.createServer((req, res) => {
  const method = req.url === "/write" ? "write" : "end";
  assert.throws(() => res[method]({}), { code: "ERR_INVALID_ARG_TYPE" });
  assert.equal(res.headersSent, false);
  res.setHeader("X-Test", "retry");
  res.statusCode = 201;
  res.write(new Uint8Array([111, 107]));
  assert.equal(res.headersSent, true);
  res.end("!");
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
try {
  for (const path of ["/write", "/end"]) {
    const result = await new Promise((resolve, reject) => {
      const req = http.get({ host: "127.0.0.1", port: server.address().port, path }, res => {
        const chunks = [];
        res.on("data", chunk => chunks.push(chunk));
        res.on("error", reject);
        res.on("end", () => resolve([res.statusCode, res.headers["x-test"], Buffer.concat(chunks).toString()]));
      });
      req.on("error", reject);
    });
    assert.deepEqual(result, [201, "retry", "ok!"]);
  }
} finally {
  server.close();
}

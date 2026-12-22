import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

const server = spawn(process.argv[2], { stdio: ["pipe", "pipe", "inherit"] });
const send = (message) =>
  server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
const fail = (reason) => {
  console.error(reason);
  server.kill();
  process.exit(1);
};

setTimeout(() => fail("server did not respond in 20 seconds"), 20_000);
server.on("error", (error) => fail(error.message));
server.on("exit", (code) => fail(`server exited with code ${code}`));

createInterface({ input: server.stdout }).on("line", (line) => {
  const { id, result } = JSON.parse(line);
  if (id === 1) {
    send({ method: "notifications/initialized" });
    send({ id: 2, method: "tools/list", params: {} });
  } else if (id === 2) {
    if (!result?.tools?.length) fail("server returned no tools");
    console.log(`${result.tools.length} tools available`);
    server.removeAllListeners("exit");
    server.kill();
    process.exit(0);
  }
});

send({
  id: 1,
  method: "initialize",
  params: {
    protocolVersion: "2024-11-05",
    capabilities: {},
    clientInfo: { name: "smoke-test", version: "1.0.0" },
  },
});

import { readdirSync, readFileSync } from "node:fs";
import assert from "node:assert/strict";
import test from "node:test";

const configPath = new URL("../src-tauri/tauri.conf.json", import.meta.url);
const config = JSON.parse(readFileSync(configPath, "utf8"));

test("one local Kizunami window uses the approved icon path", () => {
  assert.deepEqual(config.app.windows, [{ title: "Kizunami" }]);
  assert.deepEqual(config.bundle.icon, ["icons/kizunami.ico"]);
  assert.equal(config.bundle.active, false);
});

test("the interface has no command grants or remote content sources", () => {
  const { capabilities, csp } = config.app.security;
  assert.deepEqual(capabilities, []);
  // Tauri loads capability files even when the configuration lists none.
  const folder = new URL("./capabilities/", configPath);
  try {
    assert.deepEqual(readdirSync(folder, { recursive: true }), []);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
  }
  const directives = csp.split(";").map(value => value.trim()).sort();
  assert.deepEqual(directives, [
    "base-uri 'none'",
    "connect-src 'none'",
    "default-src 'none'",
    "form-action 'none'",
    "frame-src 'none'",
    "script-src 'self'",
    "style-src 'self'"
  ]);
});

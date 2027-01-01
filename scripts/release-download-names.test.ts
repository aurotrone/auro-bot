import { expect, test, setDefaultTimeout } from "bun:test";
import { join } from "node:path";

// It starts real processes (scripts/test-timeouts.ts): 5x its slowest test (61 ms on a laptop), at least 15 s, not bun's default 5 s.
setDefaultTimeout(15_000);

const script = join(import.meta.dir, "release-download-names.sh");

function downloadName(installer: string) {
  const result = Bun.spawnSync(["bash", script, installer], {
    stdout: "pipe",
    stderr: "pipe",
  });
  return {
    code: result.exitCode,
    name: result.stdout.toString().trim(),
    err: result.stderr.toString(),
  };
}

test("each installer Tauri names gets its fixed download name", () => {
  expect(downloadName("AuroBot_0.3.0_aarch64.dmg").name).toBe(
    "AuroBot-mac-arm64.dmg",
  );
  expect(downloadName("AuroBot_0.3.0_x64.dmg").name).toBe(
    "AuroBot-mac-x64.dmg",
  );
  expect(downloadName("AuroBot_0.3.0_x64-setup.exe").name).toBe(
    "AuroBot-windows-x64-setup.exe",
  );
});

test("a candidate or beta maps to the same fixed names", () => {
  expect(downloadName("AuroBot_0.3.0-rc.2_aarch64.dmg").name).toBe(
    "AuroBot-mac-arm64.dmg",
  );
  expect(downloadName("AuroBot_0.3.0-beta.1_x64-setup.exe").name).toBe(
    "AuroBot-windows-x64-setup.exe",
  );
});

test("a path is read by its file name", () => {
  expect(
    downloadName("installers/aurobot-desktop-macos/dmg/AuroBot_0.3.0_x64.dmg")
      .name,
  ).toBe("AuroBot-mac-x64.dmg");
});

test("any other file has no fixed name, and fails", () => {
  for (const name of [
    "AuroBot-mac-arm64.dmg",
    "AuroBot_0.3.0_x64.msi",
    "AuroBot_0.3.0_amd64.AppImage",
    "AuroBot_0.3.0_aarch64.dmg.sig",
    "Other_0.3.0_aarch64.dmg",
    "aurobot-desktop.exe",
  ]) {
    const result = downloadName(name);
    expect(result.code).toBe(1);
    expect(result.name).toBe("");
    expect(result.err).toContain(
      "is not an installer with a fixed download name",
    );
  }
});

// A stable release waits for every one of these to be signed before it becomes Latest, so the list
// must be exactly the names the installers map to.
test("--all lists every fixed name an installer maps to", () => {
  const all = Bun.spawnSync(["bash", script, "--all"]).stdout.toString();
  expect(all.trim().split("\n")).toEqual(
    [
      "AuroBot_0.3.0_aarch64.dmg",
      "AuroBot_0.3.0_x64.dmg",
      "AuroBot_0.3.0_x64-setup.exe",
    ].map((installer) => downloadName(installer).name),
  );
});

import { expect, test } from "bun:test";
import { readToolName } from "../tool-name";

/**
 * AuroBot's guide tools are named as questions in the Bot's voice (`how_do_i`), for the model. A step
 * in a conversation says what the Bot did instead: read as any app's tool, it said "How do I" beside
 * "AuroBot settings", a question nobody asked.
 */
test("a guide lookup's step says what the Bot did, never the question its name asks", () => {
  const said = (tool: string, running = false) =>
    readToolName(`mcp__aurobot-settings__${tool}`, running);
  expect(said("how_do_i")).toEqual({ label: "Looked up how to do it" });
  expect(said("how_do_i", true)).toEqual({ label: "Looking up how to do it" });
  expect(said("where_do_i_change")).toEqual({
    label: "Looked up where to change it",
  });
  expect(said("search_aurobot_docs", true)).toEqual({
    label: "Searching AuroBot's docs",
  });
});

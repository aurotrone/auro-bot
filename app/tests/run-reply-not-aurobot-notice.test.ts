import { expect, test } from "bun:test";
import type { Message } from "@ag-ui/core";
import { runReply } from "@/lib/channels/run-reply";

/*
 * THE CONVERSATION'S LINE IS THE BOT'S WORDS, NEVER AUROBOT'S NOTICE.
 *
 * FOUND IN THE RUN GUARD'S END-TO-END RUN (2026-12-09): a run AuroBot stopped ends with AuroBot's
 * own note to the person after the Bot's last words, stored as an assistant message whose id starts
 * `aurobot-run-guard:`. Read as the turn's newest words, the line the app reports for the
 * conversation list (and the "<Bot> replied" notice) was "AuroBot stopped this run ...", in the
 * Bot's name. The server reads a reply the same way.
 */

const NOTICE =
  "AuroBot stopped this run after 100 steps, the most a run takes when nobody is watching. What the Bot got done is above. To finish the rest, reply here and it carries on where it stopped.";

const turn = (noticeId: string): Message[] => [
  { id: "ask", role: "user", content: "Count every shelf." },
  {
    id: "bot-answer",
    role: "assistant",
    content: "I counted 100 of 150 shelves before the run stopped.",
  },
  { id: noticeId, role: "assistant", content: NOTICE },
];

test("a stopped run's line is the Bot's last words, whatever the notice's id says", () => {
  for (const id of [
    "aurobot-run-guard:run-1",
    "aurobot-run-guard:step_limit:run-1",
  ])
    expect(runReply(turn(id), new Set(["ask"]))).toEqual({
      id: "bot-answer",
      text: "I counted 100 of 150 shelves before the run stopped.",
    });
});

test("a turn whose only words are AuroBot's notice says nothing in the Bot's name", () => {
  const onlyNotice: Message[] = [
    { id: "ask", role: "user", content: "Count every shelf." },
    { id: "aurobot-run-guard:run-2", role: "assistant", content: NOTICE },
  ];
  expect(runReply(onlyNotice, new Set(["ask"]))).toBeNull();
});

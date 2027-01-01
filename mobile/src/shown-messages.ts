import type { ConversationMessage } from "./api/generated/model";
import { isMadeForTheModel } from "./shared-copy/app-note";
import { withoutAuroBotNotes } from "./shared-copy/tool-name";

/**
 * The messages a conversation shows: everything but `system`. A run records its system messages beside the reply
 * (the Bot's instructions and what it was told about its apps), and they are written for the model, not for the
 * person. The web app's chat shows none of them either (app/src/components/channels/chat-messages.ts keeps only
 * the person's words, the Bot's replies and activity).
 *
 * Nor one AuroBot made for the Bot's model in the person's role (a picture a step returned, a reminder), which the
 * server leaves out and one from before that may still send (`isMadeForTheModel`, shared/app-note.ts).
 *
 * A step's answer is shown without the notes AuroBot wrote onto it for the model (`withoutAuroBotNotes`,
 * shared/aurobot-notes.ts), as the web app reads it (`toolResultText`): every reader of a stored step starts here, so
 * none of them reads a note as the answer. A message with no note is the same object.
 */
export function shownMessages(
  messages: readonly ConversationMessage[],
): ConversationMessage[] {
  return messages.flatMap((message) => {
    if (message.role === "system") return [];
    if (message.role === "person")
      return isMadeForTheModel({
        role: "user",
        id: message.id,
        content: message.text,
      })
        ? []
        : [message];
    if (message.role !== "tool") return [message];
    const text = withoutAuroBotNotes(message.text);
    return [text === message.text ? message : { ...message, text }];
  });
}

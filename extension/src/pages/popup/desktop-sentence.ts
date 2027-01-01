/** Why Connect with AuroBot Desktop did not connect this browser, one plain sentence per code: AuroBot Desktop's own
 * error codes, and the Recorder's (no answer, the policy, an address it cannot use, AuroBot not taking Desktop's code,
 * AuroBot serving only newer Recorders, for a security problem or not). */
const SENTENCES: Record<string, string> = {
  "origin-not-allowed":
    "AuroBot Desktop does not recognise this copy of the Recorder. Connect from AuroBot in your browser instead.",
  "not-installed":
    "AuroBot Desktop has not set up AuroBot on this computer yet. Finish setting it up in AuroBot Desktop, then try again.",
  "not-running":
    "AuroBot is not running in AuroBot Desktop. Open AuroBot Desktop, then try again.",
  "not-signed-in":
    "AuroBot Desktop is not signed in to your organization. Sign in again in AuroBot Desktop, then try again.",
  "organization-unavailable":
    "AuroBot Desktop cannot hand over your organization sign-in right now. Try again later.",
  "handoff-failed":
    "AuroBot did not give AuroBot Desktop a code to connect with. Try again.",
  "timed-out": "AuroBot Desktop did not answer in time. Try again.",
  "no-answer": "AuroBot Desktop did not answer. Open it, then try again.",
  "host-failed":
    "AuroBot Desktop ran into a problem while answering. Try again, or connect from AuroBot in your browser.",
  "unknown-message":
    "This version of AuroBot Desktop does not understand the Recorder. Update AuroBot Desktop, then try again.",
  "policy-invalid":
    "Your organization's Recorder policy names an AuroBot address the Recorder cannot use. Ask your IT team.",
  "pinned-elsewhere":
    "Your organization connects the Recorder to a different AuroBot. Connect from that AuroBot instead.",
  "invalid-address":
    "AuroBot Desktop answered with an address the Recorder cannot use. Connect from AuroBot in your browser instead.",
  "exchange-refused":
    "AuroBot did not accept the code AuroBot Desktop gave the Recorder. Try again.",
  "client-update-required":
    "This AuroBot needs a newer AuroBot Recorder. Update AuroBot, then try again.",
  "client-security-update-required":
    "This version of AuroBot has a security problem. Update to keep using it.",
  "aurobot-unreachable":
    "AuroBot did not answer. Make sure AuroBot is running in AuroBot Desktop, then try again.",
};

const UNKNOWN =
  "AuroBot Desktop could not connect this browser. Try again, or connect from AuroBot in your browser.";

export function desktopSentence(code: string): string {
  return Object.hasOwn(SENTENCES, code) ? (SENTENCES[code] as string) : UNKNOWN;
}

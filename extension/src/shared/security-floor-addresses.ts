/**
 * Where the Recorder reads the security floor (shared/security-floor.ts), in order: beside the
 * update feed on downloads.copilotkit.ai, then on the Latest GitHub release. Kept here, never in
 * shared/, which every self-hosted AuroBot ships. tests/security-floor-addresses.test.ts holds it
 * equal to AuroBot Mobile's and AuroBot Desktop's.
 */
export const SECURITY_FLOOR_ADDRESSES: readonly string[] = [
  "https://downloads.copilotkit.ai/latest/security-floor.json",
  "https://github.com/aurotrone/auro-bot/releases/latest/download/security-floor.json",
];

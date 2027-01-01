/**
 * Whether this window is a Regular build's: AuroBot on Docker or Podman Compose. A native
 * Self-Contained build (`VITE_AUROBOT_NATIVE=true`) has none of Regular's own setup: vite.config.ts
 * sets it when the build compiles a native parts policy in for a computer native runs on, the same
 * test build.rs makes for `cfg(aurobot_native)` (`nativeBuildEnv`). Fixed when the window is built,
 * so a native build leaves Regular's install screen, its Podman prompts and its Start screens out
 * of the bundle. There the earlier AuroBot is reached only through the move (`Scv1Move`).
 */
export const REGULAR = import.meta.env.VITE_AUROBOT_NATIVE !== "true";

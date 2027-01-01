/*
 * Every Desktop page command the AuroBot app can call when AuroBot Desktop shows it: the commands
 * of desktop_page.rs, the two of the notification plugin, and the event plugin's listen and
 * unlisten, which the app asks to hear the window's own focus and blur
 * (lib/desktop/window-attention.ts) and does without when the shell refuses them.
 * pageRegistry.test.ts keeps this list in step with the Rust source and with the app.
 */
export const PAGE_PLUGIN = "plugin:aurobot-desktop";

export const PAGE_COMMANDS = [
  "plugin:event|listen",
  "plugin:event|unlisten",
  "plugin:notification|is_permission_granted",
  "plugin:notification|request_permission",
  "plugin:aurobot-desktop|agent_sync",
  "plugin:aurobot-desktop|ai_connection",
  "plugin:aurobot-desktop|ai_providers",
  "plugin:aurobot-desktop|appearance",
  "plugin:aurobot-desktop|await_sign_in_redirect",
  "plugin:aurobot-desktop|back_to_cloud",
  "plugin:aurobot-desktop|begin_plan_sign_in",
  "plugin:aurobot-desktop|begin_provider_sign_in",
  "plugin:aurobot-desktop|begin_sign_in_redirect",
  "plugin:aurobot-desktop|cancel_plan_sign_in",
  "plugin:aurobot-desktop|cancel_provider_sign_in",
  "plugin:aurobot-desktop|cancel_sign_in_redirect",
  "plugin:aurobot-desktop|change_ai_connection",
  "plugin:aurobot-desktop|change_connection",
  "plugin:aurobot-desktop|check_update",
  "plugin:aurobot-desktop|connection",
  "plugin:aurobot-desktop|dismiss_update",
  "plugin:aurobot-desktop|earlier_aurobot",
  "plugin:aurobot-desktop|finish_plan_sign_in",
  "plugin:aurobot-desktop|finish_provider_sign_in",
  "plugin:aurobot-desktop|install_update",
  "plugin:aurobot-desktop|intelligence",
  "plugin:aurobot-desktop|licence",
  "plugin:aurobot-desktop|licence_sign_in",
  "plugin:aurobot-desktop|licence_terms",
  "plugin:aurobot-desktop|move_to_cloud",
  "plugin:aurobot-desktop|notify",
  "plugin:aurobot-desktop|onepassword_available",
  "plugin:aurobot-desktop|onepassword_fill",
  "plugin:aurobot-desktop|open_earlier",
  "plugin:aurobot-desktop|open_in_browser",
  "plugin:aurobot-desktop|open_logs",
  "plugin:aurobot-desktop|prepare_ai_connection",
  "plugin:aurobot-desktop|quit",
  "plugin:aurobot-desktop|record_problem",
  "plugin:aurobot-desktop|remove_earlier",
  "plugin:aurobot-desktop|renew_licence",
  "plugin:aurobot-desktop|restart",
  "plugin:aurobot-desktop|save_download",
  "plugin:aurobot-desktop|save_logs",
  "plugin:aurobot-desktop|set_agent_sync",
  "plugin:aurobot-desktop|set_organization",
  "plugin:aurobot-desktop|set_usage_data",
  "plugin:aurobot-desktop|settle_ai_connection",
  "plugin:aurobot-desktop|show_download",
  "plugin:aurobot-desktop|sign_in_refused",
  "plugin:aurobot-desktop|sign_in_with_browser",
  "plugin:aurobot-desktop|sign_out",
  "plugin:aurobot-desktop|speech_abort",
  "plugin:aurobot-desktop|speech_available",
  "plugin:aurobot-desktop|speech_start",
  "plugin:aurobot-desktop|speech_stop",
  "plugin:aurobot-desktop|status",
  "plugin:aurobot-desktop|sync_agents_now",
  "plugin:aurobot-desktop|stop",
  "plugin:aurobot-desktop|stop_earlier",
  "plugin:aurobot-desktop|update_offer",
  "plugin:aurobot-desktop|usage_data",
  "plugin:aurobot-desktop|window_sign_in_failed",
  "plugin:aurobot-desktop|window_signed_in",
  "plugin:aurobot-desktop|zoom",
] as const;

export type PageCommand = (typeof PAGE_COMMANDS)[number];

/**
 * A resolved call to one of these sends the real window back to the setup screens
 * (app/src/lib/desktop/mutations.ts). `sign_in_refused` resolves only when the sign-in has ended;
 * it refuses, and the window stays, while the sign-in is kept. `window_sign_in_failed` puts the
 * setup window back at the connect screen, saying why. (`sign_in_with_browser` is not one: once
 * the browser signs in, the window goes on to AuroBot's own page, not to setup.)
 */
export const HANDBACK_COMMANDS = [
  "plugin:aurobot-desktop|change_ai_connection",
  "plugin:aurobot-desktop|change_connection",
  "plugin:aurobot-desktop|move_to_cloud",
  "plugin:aurobot-desktop|sign_in_refused",
  "plugin:aurobot-desktop|sign_out",
  "plugin:aurobot-desktop|stop",
  "plugin:aurobot-desktop|window_sign_in_failed",
] as const;

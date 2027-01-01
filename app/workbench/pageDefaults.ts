/*
 * What the fake AuroBot Desktop answers the app's page commands when a scene sets no answer: a Mac
 * that runs AuroBot on this computer, up to date, with a Claude plan. Each value is checked against
 * the type the app reads it as, so a change to the app's type fails `tsc` here.
 * Pattern: app/tests/move-to-cloud-settings.test.tsx (`desktopApp()`).
 */

import type { AgentSync } from "@/lib/agent-sync/queries";
import type {
  beginPlanSignIn,
  ProviderSignIn,
  prepareAiConnection,
} from "@/lib/ai-connection/desktop";
import type { AiProvider } from "@/lib/ai-connection/providers";
import type {
  DesktopAiConnection,
  DesktopAppUpdate,
  DesktopAppUpdateCheck,
  DesktopStatus,
  DesktopUsageData,
} from "@/lib/desktop/queries";
import type { NotificationPermissionState } from "@/lib/notifications/permission";
import type {
  Answer,
  FallbackAnswer,
} from "../../desktop/src/fakeNative/control";
import {
  HANDBACK_COMMANDS,
  type PageCommand,
} from "../../desktop/src/fakeNative/pageRegistry";

/** What `connection` answers before the app reads it (desktopConnectionQueryOptions). */
type RawConnection = {
  mode?: string;
  address?: string | null;
  moveToCloud?: boolean;
};

/** One row of `ai_providers`, as desktop/src-tauri/src/provider.rs sends it. */
type DesktopProvider = Pick<
  AiProvider,
  "id" | "name" | "summary" | "logins" | "mark"
> & { caution: { says: string; reads_more_at: string } | null };

const MB = 1_000_000;

/**
 * Coding agents as `desktop_agent_sync::view` answers on a Mac with Claude Code and Codex: Codex
 * kept in step since an hour ago, Claude Code found and not yet turned on, Cursor not installed.
 */
const AGENT_SYNC: AgentSync = {
  everyMinutes: 60,
  windowDays: 30,
  sources: [
    {
      id: "claude-code",
      name: "Claude Code",
      found: true,
      on: false,
      conversations: true,
      setup: true,
      syncing: false,
      lastSyncedAt: null,
      lastError: null,
      lastConversations: null,
      lastSecretsDropped: 0,
    },
    {
      id: "codex",
      name: "Codex",
      found: true,
      on: true,
      conversations: true,
      setup: true,
      syncing: false,
      lastSyncedAt: Date.now() - 60 * 60 * 1000,
      lastError: null,
      lastConversations: 14,
      lastSecretsDropped: 2,
    },
    {
      id: "cursor",
      name: "Cursor",
      found: false,
      on: false,
      conversations: true,
      setup: true,
      syncing: false,
      lastSyncedAt: null,
      lastError: null,
      lastConversations: null,
      lastSecretsDropped: 0,
    },
  ],
};

/** `set_agent_sync` as the desktop app answers it: the change, and a tool turned on syncing. */
function changeAgentSync(args: Record<string, unknown> | undefined): AgentSync {
  const change = (args ?? {}) as {
    source?: string;
    on?: boolean;
    conversations?: boolean;
    setup?: boolean;
  };
  AGENT_SYNC.sources = AGENT_SYNC.sources.map((source) => {
    if (source.id !== change.source) return source;
    const on = change.on ?? source.on;
    return {
      ...source,
      on,
      conversations: change.conversations ?? source.conversations,
      setup: change.setup ?? source.setup,
      syncing: on && !source.on,
    };
  });
  return AGENT_SYNC;
}

const STATUS = {
  aurobotRunning: true,
  aurobotHeld: true,
  processes: [
    { name: "server", memoryBytes: 412 * MB },
    { name: "worker", memoryBytes: 230 * MB },
  ],
  containers: [{ name: "aurobot-postgres", memoryBytes: 180 * MB }],
  intelligenceStack: "aurobot-intelligence",
  intelligenceContainers: [
    { name: "aurobot-intelligence-api", memoryBytes: 310 * MB },
    { name: "aurobot-intelligence-db", memoryBytes: 140 * MB },
  ],
  engine: "podman",
  root: "/Users/sam/AuroBot",
  appPort: 3010,
  version: "1.2.0",
  build: "Built 2026-11-21 from main",
  logFolder: "/Users/sam/Library/Logs/ai.copilotkit.aurobot.desktop",
} satisfies DesktopStatus;

/** The setup window's list (provider.rs `catalogue()`), in its order and words. */
const PROVIDERS = [
  {
    id: "openai",
    name: "OpenAI",
    summary: "Sign in with ChatGPT Plus, Pro, Team or Enterprise.",
    logins: ["plan", "api-key"],
    mark: "openai",
    caution: null,
  },
  {
    id: "anthropic",
    name: "Anthropic",
    summary: "Sign in with a Claude Pro, Max, Team or Enterprise plan.",
    logins: ["plan", "api-key"],
    mark: "anthropic",
    caution: {
      says: "A Claude plan carries a separate monthly pool of Agent SDK credits. When that pool is empty, Bots stop until it renews or you add API credits.",
      reads_more_at:
        "https://support.anthropic.com/en/articles/11145838-using-claude-code-with-your-pro-or-max-plan",
    },
  },
  {
    id: "google",
    name: "Google Gemini",
    summary: "Use a Google AI Studio key or sign in for Gemini API access.",
    logins: ["endpoint", "oauth"],
    mark: "google-color",
    caution: null,
  },
  {
    id: "xai",
    name: "Grok",
    summary: "Use a Grok API key or sign in to your Grok account.",
    logins: ["endpoint", "oauth"],
    mark: null,
    caution: null,
  },
  {
    id: "openai-compatible",
    name: "Any OpenAI-compatible endpoint",
    summary: "Azure, Bedrock, Mistral, DeepSeek, Ollama, vLLM or your own.",
    logins: ["endpoint"],
    mark: null,
    caution: null,
  },
] satisfies DesktopProvider[];

const handbacks = Object.fromEntries(
  HANDBACK_COMMANDS.map((command) => [command, null]),
) as Record<(typeof HANDBACK_COMMANDS)[number], null>;

export const PAGE_DEFAULTS: Partial<Record<PageCommand, unknown>> = {
  "plugin:aurobot-desktop|record_problem": null,
  "plugin:aurobot-desktop|save_logs": null,
  "plugin:aurobot-desktop|connection": {
    mode: "local",
    address: null,
    moveToCloud: false,
  } satisfies RawConnection,
  "plugin:aurobot-desktop|status": STATUS,
  "plugin:aurobot-desktop|update_offer": {
    version: null,
    current: "1.2.0",
    installing: null,
    updatesItself: true,
    ready: null,
  } satisfies DesktopAppUpdate,
  "plugin:aurobot-desktop|check_update": {
    found: "upToDate",
    current: "1.2.0",
  } satisfies DesktopAppUpdateCheck,
  "plugin:aurobot-desktop|usage_data": {
    shared: true,
    offByEnvironment: false,
  } satisfies DesktopUsageData,
  "plugin:aurobot-desktop|ai_connection": {
    kind: "claude-plan",
    model: null,
    endpointHost: null,
  } satisfies DesktopAiConnection,
  "plugin:aurobot-desktop|ai_providers": PROVIDERS,
  "plugin:aurobot-desktop|begin_plan_sign_in": {
    url: "https://aurobot.example.com/plan-sign-in",
  } satisfies Awaited<ReturnType<typeof beginPlanSignIn>>,
  "plugin:aurobot-desktop|finish_plan_sign_in": null,
  "plugin:aurobot-desktop|cancel_plan_sign_in": null,
  "plugin:aurobot-desktop|begin_provider_sign_in": {
    attemptId: "attempt-1",
    url: "https://aurobot.example.com/provider-sign-in",
    userCode: "WXYZ-1234",
  } satisfies ProviderSignIn,
  "plugin:aurobot-desktop|finish_provider_sign_in": null,
  "plugin:aurobot-desktop|cancel_provider_sign_in": null,
  "plugin:aurobot-desktop|prepare_ai_connection": {
    ready: true,
  } satisfies Awaited<ReturnType<typeof prepareAiConnection>>,
  "plugin:aurobot-desktop|settle_ai_connection": null,
  "plugin:notification|is_permission_granted": true,
  "plugin:notification|request_permission":
    "granted" satisfies NotificationPermissionState,
  "plugin:aurobot-desktop|speech_available": "available",
  "plugin:aurobot-desktop|appearance": null,
  "plugin:aurobot-desktop|zoom": null,
  "plugin:aurobot-desktop|notify": null,
  "plugin:aurobot-desktop|open_logs": null,
  "plugin:aurobot-desktop|restart": null,
  "plugin:aurobot-desktop|quit": null,
  "plugin:aurobot-desktop|dismiss_update": null,
  "plugin:aurobot-desktop|set_organization": null,
  "plugin:aurobot-desktop|speech_abort": null,
  "plugin:aurobot-desktop|speech_stop": null,
  // Nothing read yet: no license banner. A scene sets a license that ends soon.
  "plugin:aurobot-desktop|licence": null,
  "plugin:aurobot-desktop|renew_licence": { outcome: "completed" },
  "plugin:aurobot-desktop|licence_terms": {
    status: "required",
    accepted: false,
    version: "developer-edition-2026-10-01-web",
    url: "https://aurobot.example.com/license-agreement",
    organizationName: "Acme",
  },
  "plugin:aurobot-desktop|licence_sign_in": { signedIn: true },
  ...handbacks,
};

export const SCRIPTED: Partial<
  Record<PageCommand, (args: Record<string, unknown> | undefined) => unknown>
> = {
  "plugin:aurobot-desktop|intelligence": (args) =>
    args?.action === "status"
      ? { readiness: "ready" }
      : { outcome: "completed" },
  "plugin:aurobot-desktop|set_usage_data": (args) =>
    ({
      shared: Boolean(args?.share),
      offByEnvironment: false,
    }) satisfies DesktopUsageData,
  "plugin:aurobot-desktop|agent_sync": () => AGENT_SYNC,
  "plugin:aurobot-desktop|set_agent_sync": changeAgentSync,
  "plugin:aurobot-desktop|sync_agents_now": () => AGENT_SYNC,
};

/** The page commands with no default, and why. */
export const NO_DEFAULT: Readonly<Partial<Record<PageCommand, string>>> = {
  "plugin:aurobot-desktop|speech_start": "No scene drives speech yet.",
  "plugin:aurobot-desktop|begin_sign_in_redirect":
    "No scene drives a sign-in redirect yet. Refused, the app falls back to a paste or a code.",
  "plugin:aurobot-desktop|await_sign_in_redirect":
    "Asked only after begin_sign_in_redirect answers.",
  "plugin:aurobot-desktop|cancel_sign_in_redirect":
    "Asked only after begin_sign_in_redirect answers.",
  "plugin:aurobot-desktop|install_update":
    "An update moves through update_offer while it installs. A scene sets those answers.",
};

/**
 * The fallback of the shared native control in the app frame: a scripted answer, then a default.
 * Any other command is refused with a string, as Tauri refuses an unknown command.
 */
export function pageFallback(): FallbackAnswer {
  return (command, args) => {
    const scripted = SCRIPTED[command as PageCommand];
    if (scripted) return scripted(args);
    if (command in PAGE_DEFAULTS) return PAGE_DEFAULTS[command as PageCommand];
    throw `command ${command} not found`;
  };
}

/** The answers of a window connected to an AuroBot at `address`. */
export function connectedAnswers(address: string): Record<string, Answer> {
  return {
    "plugin:aurobot-desktop|connection": {
      mode: "value",
      value: { mode: "connected", address } satisfies RawConnection,
    },
  };
}

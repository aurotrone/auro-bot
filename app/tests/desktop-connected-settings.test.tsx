/**
 * AuroBot Desktop can show an AuroBot that runs on this computer, or one it is connected to at an address. Connected,
 * nothing of AuroBot runs here, so Settings → Computer says where the app is connected and offers the two ways out
 * (sign out, or go back to AuroBot on this computer) in place of the services, memory and install folder of a local
 * AuroBot. The app's own version, updates and log folder stay, since those are about the app.
 *
 * The page holds no sign-in of its own there: the desktop app keeps it. So signing out, from Settings or from the
 * account menu, is asked of the desktop app, and a sign-in that stopped working sends the person back to the desktop
 * app's setup, never to the web sign-in screen.
 *
 * A desktop app from before it could connect refuses the question, and is read as AuroBot on this computer.
 */
import {
  afterAll,
  afterEach,
  beforeAll,
  beforeEach,
  expect,
  test,
} from "bun:test";
import { GlobalRegistrator } from "@happy-dom/global-registrator";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  createMemoryHistory,
  createRootRoute,
  createRouter,
  RouterProvider,
} from "@tanstack/react-router";
import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import type { ComponentType } from "react";
import { keepSignUpClick, keptSignUpClick } from "@/lib/auth/hosted";
import { signOutMutationOptions } from "@/lib/auth/mutations";
import { deploymentKeys } from "@/lib/deployment/queries";
import type { DesktopStatus } from "@/lib/desktop/queries";
import { Route as AuthedRoute } from "@/routes/_authed";
import { Route as ComputerRoute } from "@/routes/_authed/settings/computer";
import { settleReactWork } from "./settle-react-work";

const ADDRESS = "https://aurobot.northwind.example";

/** What a connected desktop app answers `status` with: the app's own facts and nothing of a local AuroBot. */
const CONNECTED_STATUS: DesktopStatus = {
  aurobotRunning: false,
  aurobotHeld: false,
  processes: [],
  containers: [],
  intelligenceStack: null,
  intelligenceContainers: [],
  engine: null,
  root: "",
  appPort: null,
  version: "1.1.0",
  build: "Built 2026-11-15 18:30 UTC from 795f619 on main",
  logFolder: "/Users/me/Library/Logs/ai.copilotkit.aurobot.desktop",
};

const LOCAL_STATUS: DesktopStatus = {
  ...CONNECTED_STATUS,
  aurobotRunning: true,
  aurobotHeld: true,
  engine: "podman",
  root: "/Users/me/AuroBot",
  appPort: 3010,
};

/** `movable`: AuroBot on this computer, in a desktop build that offers AuroBot Cloud. */
type Shell = "connected" | "local" | "movable" | "older";

/** Every command the page asked the desktop app, in order. */
let asked: string[] = [];
/** Every address the page asked the server. */
let fetched: string[] = [];
/** What `earlier_aurobot` answers: the earlier AuroBot kept here, none, or a desktop app from before it. */
let earlier: unknown = null;
/** What `remove_earlier` refuses with, or null when it removes it all. */
let removeRefusal: string | null = null;
/** The arguments of each `remove_earlier`. */
let removeArgs: unknown[] = [];
/** What `remove_earlier` says once it removed it; then none is kept any more. */
let removeSaid: string[] = [];
const originalFetch = globalThis.fetch;

function installShell(kind: Shell) {
  (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
    transformCallback: () => 0,
    invoke: async (command: string, args?: unknown) => {
      const name = command.replace("plugin:aurobot-desktop|", "");
      asked.push(name);
      if (name === "earlier_aurobot") {
        if (earlier === "older") throw `command ${command} not found`;
        return earlier;
      }
      if (name === "remove_earlier") {
        removeArgs.push(args);
        if (removeRefusal) throw removeRefusal;
        earlier = null;
        return removeSaid;
      }
      if (name === "open_earlier" || name === "stop_earlier") return null;
      if (name === "connection") {
        if (kind === "older") throw "command connection not found";
        return kind === "connected"
          ? { mode: "connected", address: ADDRESS }
          : kind === "movable"
            ? { mode: "local", address: null, moveToCloud: true }
            : { mode: "local", address: null };
      }
      if (name === "status")
        return kind === "connected" ? CONNECTED_STATUS : LOCAL_STATUS;
      if (name === "update_offer")
        return { version: null, current: "1.1.0", installing: null };
      if (
        name === "sign_out" ||
        name === "change_connection" ||
        name === "move_to_cloud"
      )
        return null;
      throw `command ${command} not found`;
    },
  };
}

beforeAll(() => {
  GlobalRegistrator.register({ url: "http://127.0.0.1:3010/" });
});
beforeEach(() => {
  asked = [];
  fetched = [];
  earlier = null;
  removeRefusal = null;
  removeArgs = [];
  removeSaid = [];
  globalThis.fetch = Object.assign(
    async (input: RequestInfo | URL) => {
      const url = typeof input === "string" ? input : input.toString();
      fetched.push(new URL(url, "http://127.0.0.1:3010").pathname);
      if (url.includes("/api/auth/sign-out"))
        return Response.json({ success: true });
      return Response.json({ error: "not served" }, { status: 401 });
    },
    { preconnect: originalFetch.preconnect },
  );
});
afterEach(() => {
  cleanup();
  globalThis.fetch = originalFetch;
  delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
});
afterAll(async () => {
  await settleReactWork();
  GlobalRegistrator.unregister();
});

function newQueryClient() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  queryClient.setQueryDefaults(deploymentKeys.capabilities(), {
    staleTime: Number.POSITIVE_INFINITY,
  });
  queryClient.setQueryData(deploymentKeys.capabilities(), {
    generativeUi: true,
    selfHostBanner: false,
    localEvaluation: false,
    edition: "team",
  });
  return queryClient;
}

function renderComputer(kind: Shell) {
  installShell(kind);
  const Page = ComputerRoute.options.component as ComponentType;
  const router = createRouter({
    routeTree: createRootRoute({ component: () => <Page /> }),
    history: createMemoryHistory({ initialEntries: ["/"] }),
  });
  return render(
    <QueryClientProvider client={newQueryClient()}>
      <RouterProvider router={router as never} />
    </QueryClientProvider>,
  );
}

test("connected, Settings → Computer says where the app is connected and shows nothing of a local AuroBot", async () => {
  const view = renderComputer("connected");
  await view.findByRole("heading", { name: "Connection" });
  expect(view.getByText(ADDRESS)).toBeTruthy();
  expect(view.getByRole("button", { name: "Sign out" })).toBeTruthy();
  expect(view.getByRole("button", { name: "Use this computer" })).toBeTruthy();
  // The app itself: its version and its log folder stay.
  expect(await view.findByText("Version 1.1.0")).toBeTruthy();
  expect(view.getByRole("button", { name: "Open log folder" })).toBeTruthy();
  // Nothing AuroBot runs here: no services, no install folder, no engine.
  expect(view.queryByRole("heading", { name: "App" })).toBeNull();
  expect(view.queryByText("Software AuroBot runs on")).toBeNull();
  expect(view.queryByText("Installed in")).toBeNull();
  expect(view.queryByRole("button", { name: "Stop" })).toBeNull();
  expect(view.queryByRole("button", { name: "Restart" })).toBeNull();
  const header = view
    .getByRole("heading", { level: 1, name: "Computer" })
    .closest("header");
  expect(header?.textContent).toContain(
    "Connect the browsers you teach your Bots in, and see which AuroBot this app is connected to.",
  );
  expect(header?.textContent).not.toContain("runs on this computer");
});

test("with AuroBot on this computer, its services are as they were, and the way to connect to an AuroBot instead is offered", async () => {
  const view = renderComputer("local");
  await view.findByRole("heading", { name: "App" });
  expect(view.getByText("Installed in")).toBeTruthy();
  expect(view.queryByText("Connected to")).toBeNull();
  await view.findByRole("heading", { name: "Connection" });
  expect(view.getByText("AuroBot runs on this computer")).toBeTruthy();
});

test("Connect to an AuroBot asks first, saying AuroBot stops here and nothing is lost, then asks the desktop app", async () => {
  const view = renderComputer("local");
  fireEvent.click(
    await view.findByRole("button", { name: "Connect to an AuroBot" }),
  );
  const dialog = await view.findByRole("dialog");
  expect(dialog.textContent).toContain("Connect to an AuroBot instead?");
  expect(dialog.textContent).toContain("AuroBot stops on this computer");
  expect(dialog.textContent).toContain("Nothing on this computer is lost");
  expect(asked).not.toContain("change_connection");
  fireEvent.click(
    Array.from(dialog.querySelectorAll("button")).find(
      (button) => button.textContent === "Stop and open setup",
    ) as HTMLButtonElement,
  );
  await waitFor(() => expect(asked).toContain("change_connection"));
});

test("Move to AuroBot Cloud says what happens first, then asks the desktop app to open the move", async () => {
  const view = renderComputer("movable");
  fireEvent.click(
    await view.findByRole("button", { name: "Move to AuroBot Cloud" }),
  );
  const dialog = await view.findByRole("dialog");
  expect(dialog.textContent).toContain("Move to AuroBot Cloud?");
  expect(dialog.textContent).toContain(
    "Your Bots, conversations, memory, skills, routines and files move to your AuroBot Cloud account.",
  );
  expect(dialog.textContent).toContain(
    "Connectors set up with a key stay connected. You’ll sign in to the other accounts again in AuroBot Cloud.",
  );
  expect(dialog.textContent).toContain(
    "Nothing is removed from this computer until everything has arrived and been checked.",
  );
  expect(asked).not.toContain("move_to_cloud");
  fireEvent.click(
    Array.from(dialog.querySelectorAll("button")).find(
      (button) => button.textContent === "Continue",
    ) as HTMLButtonElement,
  );
  await waitFor(() => expect(asked).toContain("move_to_cloud"));
  // Moving is not stopping: AuroBot keeps running for the move to read from.
  expect(asked).not.toContain("stop");
  expect(asked).not.toContain("change_connection");
});

test("Move to AuroBot Cloud is offered only by a desktop build that offers AuroBot Cloud", async () => {
  const view = renderComputer("local");
  await view.findByRole("button", { name: "Connect to an AuroBot" });
  expect(
    view.queryByRole("button", { name: "Move to AuroBot Cloud" }),
  ).toBeNull();
});

test("a desktop app from before it could connect is read as AuroBot on this computer", async () => {
  const view = renderComputer("older");
  await view.findByRole("heading", { name: "App" });
  expect(asked).toContain("connection");
  // It cannot connect, so it is not offered.
  expect(view.queryByRole("heading", { name: "Connection" })).toBeNull();
  expect(
    view.queryByRole("button", { name: "Connect to an AuroBot" }),
  ).toBeNull();
});

test("Sign out asks first, then asks the desktop app to sign out", async () => {
  const view = renderComputer("connected");
  fireEvent.click(await view.findByRole("button", { name: "Sign out" }));
  const dialog = await view.findByRole("dialog");
  expect(dialog.textContent).toContain(
    "Sign out of aurobot.northwind.example?",
  );
  expect(asked).not.toContain("sign_out");
  fireEvent.click(
    Array.from(dialog.querySelectorAll("button")).find(
      (button) => button.textContent === "Sign out",
    ) as HTMLButtonElement,
  );
  await waitFor(() => expect(asked).toContain("sign_out"));
});

test("Use this computer asks first, saying nothing here is lost, then asks the desktop app to switch", async () => {
  const view = renderComputer("connected");
  fireEvent.click(
    await view.findByRole("button", { name: "Use this computer" }),
  );
  const dialog = await view.findByRole("dialog");
  expect(dialog.textContent).toContain("Use AuroBot on this computer instead?");
  expect(dialog.textContent).toContain("Nothing on this computer is lost");
  expect(asked).not.toContain("change_connection");
  fireEvent.click(
    Array.from(dialog.querySelectorAll("button")).find(
      (button) => button.textContent === "Switch to this computer",
    ) as HTMLButtonElement,
  );
  await waitFor(() => expect(asked).toContain("change_connection"));
  expect(asked).not.toContain("sign_out");
});

/** What the desktop app says of the earlier AuroBot kept on this computer after its move to AuroBot Cloud. */
const EARLIER = {
  said: "Your earlier AuroBot is still on this computer, with its routines off.",
  warning:
    "Routines are off. While this is open, Bots here can still answer messages from connected apps and carry on with tasks and follow-ups that are due, even if AuroBot Cloud has already done them. Open it only to look at or copy your files, then close it.",
  question:
    "Your files are in AuroBot Cloud. Before you choose Remove, open your important files there and check that each one is complete. This can't be undone.",
  stopping: false,
  problem: null as string | null,
};

const PARTLY_REMOVED = "Some parts of the earlier AuroBot couldn't be removed.";

test("on AuroBot Cloud with the earlier AuroBot kept here, Settings says so, with the warning beside Open earlier AuroBot, which asks the desktop app", async () => {
  earlier = EARLIER;
  const view = renderComputer("connected");
  await view.findByRole("heading", {
    name: "Earlier AuroBot on this computer",
  });
  expect(view.getByText(EARLIER.said)).toBeTruthy();
  // The warning is beside the button before it is pressed.
  expect(view.getByText(EARLIER.warning)).toBeTruthy();
  expect(asked).not.toContain("open_earlier");
  fireEvent.click(view.getByRole("button", { name: "Open earlier AuroBot" }));
  await waitFor(() => expect(asked).toContain("open_earlier"));
  expect(asked).not.toContain("remove_earlier");
});

test("Remove earlier AuroBot asks the desktop app, which asks the person in its own dialog: the page asks nothing itself and sends no yes", async () => {
  earlier = EARLIER;
  const view = renderComputer("connected");
  fireEvent.click(
    await view.findByRole("button", { name: "Remove earlier AuroBot" }),
  );
  await waitFor(() => expect(asked).toContain("remove_earlier"));
  // The question is the desktop app's own dialog, never the page's.
  expect(view.queryByRole("dialog")).toBeNull();
  expect(view.queryByText(EARLIER.question)).toBeNull();
  expect(removeArgs).toEqual([undefined]);
});

test("a removal that leaves parts of the earlier AuroBot says so, and Remove stays on offer", async () => {
  earlier = EARLIER;
  removeRefusal = PARTLY_REMOVED;
  const view = renderComputer("connected");
  fireEvent.click(
    await view.findByRole("button", { name: "Remove earlier AuroBot" }),
  );
  expect((await view.findByText(PARTLY_REMOVED)).getAttribute("role")).toBe(
    "alert",
  );
  expect(
    view.getByRole("button", { name: "Remove earlier AuroBot" }),
  ).toBeTruthy();
});

test("what the desktop app says after it removed the earlier AuroBot stays on the page once the section has nothing more to offer", async () => {
  const said =
    "The earlier AuroBot was removed. Some of its data may remain in Docker.";
  earlier = EARLIER;
  removeSaid = [said];
  const view = renderComputer("connected");
  fireEvent.click(
    await view.findByRole("button", { name: "Remove earlier AuroBot" }),
  );
  expect((await view.findByText(said)).getAttribute("role")).toBe("status");
  await waitFor(() =>
    expect(
      view.queryByRole("button", { name: "Remove earlier AuroBot" }),
    ).toBeNull(),
  );
});

test("with nothing of the earlier AuroBot to open, Settings shows only what the desktop app says and Remove", async () => {
  for (const said of [
    "Kept: the software the earlier AuroBot ran on, because it holds storage that isn't the earlier AuroBot's: my-photos.",
    "A machine named aurobot is on this computer.",
  ]) {
    earlier = { ...EARLIER, said, openable: false };
    const view = renderComputer("connected");
    expect((await view.findByText(said)).textContent).toBe(said);
    expect(
      view.queryByRole("button", { name: "Open earlier AuroBot" }),
    ).toBeNull();
    expect(view.queryByText(EARLIER.warning)).toBeNull();
    expect(
      view.getByRole("button", { name: "Remove earlier AuroBot" }),
    ).toBeTruthy();
    cleanup();
  }
});

test("while the earlier AuroBot is being stopped, Settings says so and offers neither Open nor Remove", async () => {
  earlier = { ...EARLIER, stopping: true };
  const view = renderComputer("connected");
  expect(
    (await view.findByText("Stopping your earlier AuroBot…")).textContent,
  ).toBe("Stopping your earlier AuroBot…");
  expect(
    view.queryByRole("button", { name: "Open earlier AuroBot" }),
  ).toBeNull();
  expect(
    view.queryByRole("button", { name: "Remove earlier AuroBot" }),
  ).toBeNull();
});

test("an earlier AuroBot that didn't stop is said, with Try again, which asks the desktop app to stop it", async () => {
  earlier = { ...EARLIER, problem: "Couldn't stop the earlier AuroBot." };
  const view = renderComputer("connected");
  expect(
    (await view.findByText("Couldn't stop the earlier AuroBot.")).getAttribute(
      "role",
    ),
  ).toBe("alert");
  expect(
    view.queryByRole("button", { name: "Open earlier AuroBot" }),
  ).toBeNull();
  fireEvent.click(view.getByRole("button", { name: "Try again" }));
  await waitFor(() => expect(asked).toContain("stop_earlier"));
});

test("with no earlier AuroBot kept here, or a desktop app from before the section, Settings shows no such section", async () => {
  for (const answer of [null, "older"] as const) {
    earlier = answer;
    asked = [];
    const view = renderComputer("connected");
    await view.findByRole("heading", { name: "Connection" });
    await waitFor(() => expect(asked).toContain("earlier_aurobot"));
    expect(
      view.queryByRole("heading", { name: "Earlier AuroBot on this computer" }),
    ).toBeNull();
    cleanup();
  }
});

test("connected, the account menu's Sign out is the desktop app's, and the page is told it is leaving", async () => {
  installShell("connected");
  const queryClient = newQueryClient();
  const options = signOutMutationOptions(queryClient);
  const outcome = await options.mutationFn?.(undefined, {} as never);
  expect(asked).toContain("sign_out");
  expect(fetched).not.toContain("/api/auth/sign-out");
  expect(outcome).toEqual({ leaving: true });
});

test("with AuroBot on this computer or in a browser, Sign out is the web sign-out as before", async () => {
  for (const kind of ["local", "browser"] as const) {
    asked = [];
    fetched = [];
    if (kind === "local") installShell("local");
    const options = signOutMutationOptions(newQueryClient());
    const outcome = await options.mutationFn?.(undefined, {} as never);
    expect(asked).not.toContain("sign_out");
    expect(fetched).toContain("/api/auth/sign-out");
    expect(outcome).toEqual({ leaving: false });
    delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
  }
});

test("connected, a sign-in that stopped working goes back to the desktop app's setup", async () => {
  installShell("connected");
  const guard = AuthedRoute.options.beforeLoad as (input: {
    context: { queryClient: QueryClient };
    location: { pathname: string };
  }) => Promise<void>;
  await guard({
    context: { queryClient: newQueryClient() },
    location: { pathname: "/" },
  }).catch(() => undefined);
  expect(fetched).toContain("/api/v2/organizations/default/people/me");
  expect(asked).toContain("sign_out");
});

test("when the gate can't read whether this is AuroBot Cloud, it forgets a click an earlier landing kept, so the sign-in screen can't send it", async () => {
  const origin = window.location.origin;
  keepSignUpClick(origin, { ft_gclid: "Old" });
  expect(keptSignUpClick(origin)).toEqual({ ft_gclid: "Old" });
  const guard = AuthedRoute.options.beforeLoad as (input: {
    context: { queryClient: QueryClient };
    location: { pathname: string };
  }) => Promise<void>;
  // Every request here fails, the sign-in screen's answer included: the gate reads "not Cloud".
  const thrown = await guard({
    context: { queryClient: newQueryClient() },
    location: { pathname: "/" },
  }).then(
    () => null,
    (error) => error,
  );
  expect(JSON.stringify(thrown?.options ?? thrown)).toContain("/sign");
  expect(keptSignUpClick(origin)).toBeUndefined();
});

test("in a browser, a visitor who is not signed in goes to the sign-in screen and no desktop app is asked", async () => {
  const guard = AuthedRoute.options.beforeLoad as (input: {
    context: { queryClient: QueryClient };
    location: { pathname: string };
  }) => Promise<void>;
  const thrown = await guard({
    context: { queryClient: newQueryClient() },
    location: { pathname: "/" },
  }).then(
    () => null,
    (error) => error,
  );
  expect(asked).toEqual([]);
  expect(JSON.stringify(thrown?.options ?? thrown)).toContain("/sign");
});

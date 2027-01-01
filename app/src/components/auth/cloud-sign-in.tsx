import { useEffect, useRef, useState } from "react";
import { Trademarked } from "@/components/edition/brand-name";
import { SelfHostedMarks } from "@/components/edition/self-hosted-marks";
import {
  openTeamFeatures,
  TeamFeaturesDialog,
} from "@/components/edition/team-features-dialog";
import { Button, buttonVariants } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Separator } from "@/components/ui/separator";
import {
  hostedSignInAddress,
  keptClickDeps,
  keptSignUpClick,
  keptSignUpClickUntil,
  withoutSignUpAttribution,
} from "@/lib/auth/hosted";
import {
  inDesktopCookieMode,
  signInWithBrowser,
  windowReturnPath,
} from "@/lib/desktop/window-sign-in";
import { type Failure, failureOf, failureSaid } from "@/lib/load-failure";
import { cn } from "@/lib/utils";

/**
 * The sign-in screen's heading on AuroBot Cloud: AuroBot, not AuroBot Cloud, since one of its
 * choices is Self-hosted.
 */
export const CLOUD_SIGN_IN_TITLE = "Sign in to AuroBot";

/**
 * The first choice, the one primary button. The hosted sign-in makes an account for an address it
 * doesn't know, and a new account starts on a free trial (no card until it ends), so the button
 * says both in its own words, with no line of its own. It names no AuroBot Cloud: Self-hosted
 * under it says the difference.
 */
export const CLOUD_SIGN_IN_ACTION = "Sign in or start a free trial";

/**
 * The second choice: AuroBot run by the company itself. Not "AuroBot for Business", since AuroBot
 * Cloud is for business too; the marks beside it say where it runs.
 */
export const SELF_HOSTED_TITLE = "Self-hosted";

/**
 * Under the ways in, apart from them: AuroBot for Business, where it runs, and its one action. The
 * line says both ways it runs, run by us or by the company itself, and leaves booking to the
 * button, where AuroBot Desktop's tile says "Your own cloud or on-prem. Book a demo.". "Our cloud",
 * not AuroBot Cloud, since the screen names no AuroBot Cloud; short enough to stay one line beside
 * the button on a phone, in Inter too (166px of the 182px the row leaves it).
 */
export const BUSINESS_TITLE = "AuroBot for Business";
export const BUSINESS_LINE = "Our cloud or self-hosted.";
export const BOOK_A_DEMO = "Book a demo";

/** The field for a company's own AuroBot, in words anybody can follow. */
export const COMPANY_ADDRESS_LABEL = "Your company's AuroBot address";
export const COMPANY_ADDRESS_HELP =
  "Ask your IT team or whoever set up AuroBot at your company for this address.";

/** How the page leaves for another AuroBot's address. A test replaces it to see where it was sent. */
export const cloudSignInDeps = {
  open: (address: string) => window.location.assign(address),
};

/**
 * The typed address of a company's own AuroBot, as an address the browser can open, or null when it
 * is not one. No scheme is read as https, as AuroBot Desktop reads it.
 */
export function companyAuroBotAddress(typed: string): URL | null {
  const trimmed = typed.trim();
  if (trimmed.length === 0 || /\s/.test(trimmed)) return null;
  const withScheme = /^[a-z][a-z0-9+.-]*:\/\//i.test(trimmed)
    ? trimmed
    : `https://${trimmed}`;
  try {
    const url = new URL(withScheme);
    if (url.protocol !== "https:" && url.protocol !== "http:") return null;
    if (url.hostname.length === 0) return null;
    return url;
  } catch {
    return null;
  }
}

/**
 * What AuroBot Cloud's signed-out screen offers, under its heading, as three choices: signing in to
 * AuroBot Cloud, running AuroBot yourself (Self-hosted), and going to the AuroBot your company
 * already runs.
 *
 * Signing in is the hosted sign-in (`hostedSignInAddress`), which takes any email address and makes
 * an account for somebody new, so it is the one primary button. Self-hosted is the one card, and
 * opens the app's AuroBot for Business dialog as Self-hosted AuroBot: what it is and the guide to
 * set it up yourself, beside the booking calendar AuroBot Desktop's first screen shows
 * (`shared/aurobot-for-business`). Somebody whose company already runs AuroBot follows the line
 * under it, types its address, and the browser goes there, to sign in on that AuroBot.
 *
 * Only on AuroBot Cloud (`hostedSignIn`). An AuroBot a company runs itself keeps its own sign-in
 * screen, and nothing here mentions installing AuroBot on a computer.
 */
export function CloudSignIn({
  resumeUrl = window.location.origin,
}: {
  /** Where the hosted sign-in brings the browser back to (`resumeUrlFor`): home unless the sign-in screen says otherwise. */
  resumeUrl?: string;
}) {
  const [opening, setOpening] = useState(false);
  // Why the sign-in in the person's browser didn't go through, as AuroBot Desktop said it.
  const [failed, setFailed] = useState<Failure | null>(null);
  const [goingElsewhere, setGoingElsewhere] = useState(false);
  // The ad click a visitor landed with goes to the hosted sign-in on its own, and they land back
  // without it (`withoutSignUpAttribution`).
  const fromAddress = withoutSignUpAttribution(resumeUrl);
  const { returnTo } = fromAddress;
  // A landing too long to carry left its click in this tab for this return address instead (`keptSignUpClick`).
  const kept = fromAddress.attribution
    ? undefined
    : keptSignUpClickUntil(resumeUrl);
  const signInAddress = () =>
    hostedSignInAddress(
      returnTo,
      undefined,
      fromAddress.attribution ?? keptSignUpClick(resumeUrl),
    );
  // A kept click ends with its hour even on a screen left open: drawn again then, without it.
  const [, drawnAgain] = useState(0);
  const until = kept?.until;
  useEffect(() => {
    if (until === undefined) return;
    const timer = setTimeout(
      () => drawnAgain((times) => times + 1),
      Math.max(0, until - keptClickDeps.now()) + 1,
    );
    return () => clearTimeout(timer);
  }, [until]);
  /*
   * As the link is used (a click, a middle-click, a right-click to copy it), its address is the one
   * that holds then: a click kept past its hour no longer goes.
   */
  const current = (event: { currentTarget: HTMLAnchorElement }) => {
    event.currentTarget.href = signInAddress();
  };
  return (
    <div className="flex w-full flex-col">
      {/*
       * A link that looks like the primary button: the server takes the browser on to the hosted
       * sign-in and back to where sign-in would have brought them: an app's `?flow_id=` carried
       * through, else the page they were sent to sign in from (`?next=`), else home. The server
       * sends a person back only to its own origin (the server's `returnAddress`).
       */}
      <a
        aria-disabled={opening || undefined}
        className={cn(
          buttonVariants({ size: "lg" }),
          "h-10 w-full tracking-tight",
          opening && "pointer-events-none opacity-50",
        )}
        href={hostedSignInAddress(
          returnTo,
          undefined,
          fromAddress.attribution ?? kept?.attribution,
        )}
        onAuxClick={current}
        onContextMenu={current}
        onClick={(event) => {
          current(event);
          setOpening(true);
          /*
           * Inside AuroBot Desktop's window on this AuroBot's own address, the person signs in in
           * their own browser, and Desktop brings the window back signed in. A desktop app from
           * before follows the link as it always did.
           */
          if (!inDesktopCookieMode()) return;
          event.preventDefault();
          setFailed(null);
          const address = event.currentTarget.href;
          signInWithBrowser(windowReturnPath(returnTo)).then(
            (way) =>
              way === "here"
                ? cloudSignInDeps.open(address)
                : setOpening(false),
            (error: unknown) => {
              // Desktop's own sentence for why, in the sign-in screen's place for one.
              setFailed(failureOf(error, "Couldn't open sign-in. Try again."));
              setOpening(false);
            },
          );
        }}
      >
        {opening ? "Opening sign-in…" : CLOUD_SIGN_IN_ACTION}
      </a>
      {failed ? (
        <p className="mt-3 text-center text-sm text-destructive" role="alert">
          {failureSaid(failed)}
        </p>
      ) : null}
      <div className="my-6 flex items-center gap-3">
        <Separator className="flex-1" />
        <span className="text-muted-foreground text-xs">or</span>
        <Separator className="flex-1" />
      </div>
      {/*
       * Self-hosted: an outline button the size and shape of the one above, so the choices share
       * one look, set apart from signing in by the "or". Its name, and the marks of where it runs
       * on the right; it opens the dialog, where booking a demo and setting it up yourself are.
       */}
      <Button
        className="h-10 w-full justify-between px-4 tracking-tight"
        onClick={() => openTeamFeatures("sign_in", "self-hosted")}
        size="lg"
        type="button"
        variant="outline"
      >
        {SELF_HOSTED_TITLE}
        <SelfHostedMarks className="text-muted-foreground" />
      </Button>
      {goingElsewhere ? (
        <GoToCompanyAuroBot />
      ) : (
        <p className="mt-4 text-center text-muted-foreground text-sm">
          Already have AuroBot at work?{" "}
          <button
            className="underline underline-offset-4 hover:text-foreground"
            onClick={() => setGoingElsewhere(true)}
            type="button"
          >
            Go to it
          </button>
          .
        </p>
      )}
      {/*
       * AuroBot for Business, under the ways in and set apart from them, for a company weighing
       * AuroBot: Book a demo opens the dialog's AuroBot for Business page beside its booking
       * calendar. The calendar stays in the dialog, so the sign-in screen loads no scheduler for
       * the many who only came to sign in.
       */}
      <section
        aria-labelledby="sign-in-business"
        className="mt-20 flex items-center justify-between gap-3 border-t pt-8"
      >
        <div className="flex flex-col gap-0.5">
          <h2 className="font-medium text-sm" id="sign-in-business">
            <Trademarked>{BUSINESS_TITLE}</Trademarked>
          </h2>
          <p className="text-muted-foreground text-sm">{BUSINESS_LINE}</p>
        </div>
        <Button
          onClick={() => openTeamFeatures("sign_in")}
          size="sm"
          type="button"
          variant="secondary"
        >
          {BOOK_A_DEMO}
        </Button>
      </section>
      <TeamFeaturesDialog />
    </div>
  );
}

/**
 * The address of the AuroBot a company runs itself, and the way there: the browser leaves for that
 * address, where the person signs in to their company's AuroBot. Nothing is checked from here, since
 * this page can't ask another AuroBot anything before the person is on it.
 */
function GoToCompanyAuroBot() {
  const [address, setAddress] = useState("");
  const [problem, setProblem] = useState<string | null>(null);
  const [leaving, setLeaving] = useState(false);
  // Focused as it appears: it is what the link above asked for.
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => {
    field.current?.focus();
  }, []);
  return (
    <form
      className="mt-4 flex flex-col"
      noValidate
      onSubmit={(submission) => {
        submission.preventDefault();
        const url = companyAuroBotAddress(address);
        if (url === null) {
          setProblem(
            "Enter your company's AuroBot address, such as aurobot.example.com.",
          );
          return;
        }
        if (url.origin === window.location.origin) {
          setProblem("That's AuroBot Cloud. Sign in above.");
          return;
        }
        setProblem(null);
        setLeaving(true);
        cloudSignInDeps.open(url.href);
      }}
    >
      <Label className="mb-2" htmlFor="company-aurobot-address">
        <Trademarked>{COMPANY_ADDRESS_LABEL}</Trademarked>
      </Label>
      <Input
        aria-describedby={
          problem
            ? "company-aurobot-help company-aurobot-problem"
            : "company-aurobot-help"
        }
        aria-invalid={problem ? true : undefined}
        autoCapitalize="none"
        autoComplete="url"
        autoCorrect="off"
        id="company-aurobot-address"
        inputMode="url"
        onChange={(event) => {
          setAddress(event.target.value);
          setProblem(null);
        }}
        placeholder="aurobot.example.com"
        ref={field}
        spellCheck={false}
        type="text"
        value={address}
      />
      <p
        className="mt-2 text-pretty text-muted-foreground text-xs"
        id="company-aurobot-help"
      >
        <Trademarked>{COMPANY_ADDRESS_HELP}</Trademarked>
      </p>
      {problem ? (
        <p
          className="mt-2 text-destructive text-sm"
          id="company-aurobot-problem"
          role="alert"
        >
          <Trademarked>{problem}</Trademarked>
        </p>
      ) : null}
      <Button
        className="mt-2 h-10 w-full tracking-tight"
        disabled={leaving || address.trim().length === 0}
        size="lg"
        type="submit"
        variant="outline"
      >
        {leaving ? (
          "Opening…"
        ) : (
          <Trademarked>Go to your company's AuroBot</Trademarked>
        )}
      </Button>
    </form>
  );
}

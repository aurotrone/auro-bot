import { UPDATE_STEPS_URL } from "@/components/admin/aurobot-update-notice";
import {
  IconDownload,
  IconExternalLink,
  IconShieldExclamation,
} from "@/components/icons";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import type { SettingsToolCardProps } from "./registry";
import {
  NotSet,
  SettingsReadCard,
  SettingsRow,
  SettingsSection,
} from "./settings-read-card";

/**
 * `get_aurobot_update`, for an admin: the release this AuroBot runs beside the newest one, and
 * whether CopilotKit has said the running one has a security problem, as Admin's notice says it,
 * with the release notes and the update steps, opening Admin.
 */

type Output = {
  current?: string;
  latest?: string | null;
  updateAvailable?: boolean;
  security?: boolean;
  releaseNotesUrl?: string | null;
};

const linkClass =
  "inline-flex items-center gap-1 underline underline-offset-2 [&_svg]:size-3.5";

export function GetAuroBotUpdateCard({
  output,
  state,
  reason,
}: SettingsToolCardProps) {
  const read = (output ?? {}) as Output;
  const security = read.security === true;
  const behind = read.updateAvailable === true;
  return (
    <SettingsReadCard
      caption={
        security
          ? "Update this AuroBot."
          : behind
            ? "A newer AuroBot is out."
            : read.latest
              ? "AuroBot is up to date."
              : "The newest release isn't known yet."
      }
      icon={security ? IconShieldExclamation : IconDownload}
      link={{ to: "/admin", label: "Open Admin" }}
      state={state}
      title="AuroBot version"
      {...(reason ? { reason } : {})}
    >
      {security ? (
        // In the warning tone, as Admin's notice draws it.
        // A status, not an alert: a conversation read again later shouldn't announce it again.
        <Alert data-aurobot-update="security" role="status" variant="warning">
          <IconShieldExclamation />
          <AlertTitle>This AuroBot has a security problem</AlertTitle>
          <AlertDescription>
            {read.latest
              ? `${read.latest} fixes it.`
              : "The newest release fixes it."}{" "}
            Update it with Helm or Docker Compose.
          </AlertDescription>
        </Alert>
      ) : null}
      <SettingsSection title="Releases">
        <SettingsRow label="This AuroBot runs">
          {read.current ?? ""}
        </SettingsRow>
        <SettingsRow label="Newest release">
          {read.latest ?? <NotSet>Not known yet</NotSet>}
        </SettingsRow>
      </SettingsSection>
      {behind || security ? (
        <div className="flex flex-wrap gap-x-4 gap-y-1 text-sm">
          <a
            className={linkClass}
            data-aurobot-update-link="update-steps"
            href={UPDATE_STEPS_URL}
            rel="noreferrer"
            target="_blank"
          >
            How to update
            <IconExternalLink aria-hidden />
          </a>
          {read.releaseNotesUrl ? (
            <a
              className={linkClass}
              data-aurobot-update-link="release-notes"
              href={read.releaseNotesUrl}
              rel="noreferrer"
              target="_blank"
            >
              What's new
              <IconExternalLink aria-hidden />
            </a>
          ) : null}
        </div>
      ) : null}
    </SettingsReadCard>
  );
}

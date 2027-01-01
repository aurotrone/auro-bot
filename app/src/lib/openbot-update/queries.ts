import { queryOptions } from "@tanstack/react-query";
import type { AuroBotUpdate } from "@/lib/api/generated/model";
import { getAuroBotUpdate } from "@/lib/api/generated/organization-settings/organization-settings";
import { DEPLOYMENT_ORGANIZATION, organizationId } from "@/lib/api/request";
import { isOrganizationAdmin } from "@/lib/auth/roles";
import { ClientError } from "@/lib/client";
import { currentOrganizationId } from "@/lib/organizations/current";

/**
 * Whether a newer AuroBot is out, for the admins of an AuroBot a company runs itself
 * (`getAuroBotUpdate`). The server looks, once a day, and the answer is what it last found: the
 * release it runs, the newest one published, and whether CopilotKit has said this release has a
 * security problem.
 */
export type { AuroBotUpdate };

export const aurobotUpdateKeys = {
  all: ["aurobot-update"] as const,
  status: () => ["aurobot-update", "status"] as const,
};

/**
 * Whether to ask at all: only where the server says it looks (`aurobotUpdates` on the deployment),
 * only for an admin, and only in the organization `default`, the one it is answered in. Nowhere
 * else is anything asked, so a member, AuroBot Cloud, AuroBot Desktop and an installation whose
 * check is turned off send no request. A server older than the field never says it looks, so it is
 * never asked either.
 */
export function asksForAuroBotUpdate(
  capabilities: { aurobotUpdates?: boolean } | undefined,
  role: string | null | undefined,
  organization: string | undefined = currentOrganizationId(),
): boolean {
  return (
    capabilities?.aurobotUpdates === true &&
    isOrganizationAdmin(role) &&
    organization === DEPLOYMENT_ORGANIZATION
  );
}

/**
 * The server's answer, or null where it doesn't look after all: 404 UPDATE_CHECK_UNAVAILABLE (or a
 * bare 404 from a server without the route) reads as nothing to show.
 */
export function aurobotUpdateQueryOptions() {
  return queryOptions({
    queryKey: aurobotUpdateKeys.status(),
    queryFn: async ({ signal }): Promise<AuroBotUpdate | null> => {
      try {
        return await getAuroBotUpdate(organizationId(), {
          signal,
          fallback: "Couldn't check for a newer AuroBot.",
        });
      } catch (error) {
        if (error instanceof ClientError && error.status === 404) return null;
        throw error;
      }
    },
    // The server keeps its answer for a day and looks again by itself, so an hour here is plenty.
    staleTime: 60 * 60 * 1000,
  });
}

/** Whether the answer is one to tell an admin about: a newer release, or a security problem. */
export function updateToShow(
  update: AuroBotUpdate | null | undefined,
): update is AuroBotUpdate {
  return !!update && (update.security || update.updateAvailable);
}

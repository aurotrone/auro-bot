import { GetMyBotsCard } from "./get-my-bots-card";
import { GetMySettingsCard } from "./get-my-settings-card";
import { GetAuroBotUpdateCard } from "./get-aurobot-update-card";
import { GetOrganizationSettingsCard } from "./get-organization-settings-card";
import { HowDoICard } from "./how-do-i-card";
import type { SettingsToolCards } from "./registry";
import { WhereDoIChangeCard } from "./where-do-i-change-card";

/**
 * The cards for reading settings and finding a screen: `get_my_settings`, `get_my_bots`,
 * `get_organization_settings`, `get_aurobot_update` (whether a newer AuroBot is out),
 * `where_do_i_change`, and `how_do_i`, the steps to do a job yourself.
 */
export const coreSettingsToolCards: SettingsToolCards = {
  get_my_settings: GetMySettingsCard,
  get_my_bots: GetMyBotsCard,
  get_organization_settings: GetOrganizationSettingsCard,
  get_aurobot_update: GetAuroBotUpdateCard,
  where_do_i_change: WhereDoIChangeCard,
  how_do_i: HowDoICard,
};

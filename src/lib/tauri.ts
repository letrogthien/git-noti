import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type AppTheme = "Dark" | "Light";

export interface AccountSummary {
  id: string;
  domain: string;
  base_url: string;
  username: string;
  display_name: string;
  is_oauth: boolean;
  enabled: boolean;
}

export interface AppStateDto {
  accounts: AccountSummary[];
  poll_interval_secs: number;
  theme: AppTheme;
  desktop_notifications: boolean;
  do_not_disturb: boolean;
  saved_oauth_clients: Record<string, string>;
  unread_count: number;
  oauth_redirect_uri: string;
  oauth_scopes: string;
}

export interface UpdateSettingsPayload {
  poll_interval_secs?: number;
  theme?: AppTheme;
  desktop_notifications?: boolean;
  do_not_disturb?: boolean;
}

export const api = {
  getState: () => invoke<AppStateDto>("get_state"),
  normalizeDomain: (domain: string) =>
    invoke<[string, string]>("normalize_domain", { domain }),
  openExternalUrl: (url: string) => invoke<void>("open_external_url", { url }),
  startOAuth: (domain: string, clientId: string, clientSecret?: string) =>
    invoke<AppStateDto>("start_oauth", {
      domain,
      clientId,
      clientSecret: clientSecret || null,
    }),
  connectPat: (domain: string, token: string) =>
    invoke<AppStateDto>("connect_pat", { domain, token }),
  toggleAccount: (accountId: string, enabled: boolean) =>
    invoke<AppStateDto>("toggle_account", { accountId, enabled }),
  removeAccount: (accountId: string) =>
    invoke<AppStateDto>("remove_account", { accountId }),
  updateSettings: (payload: UpdateSettingsPayload) =>
    invoke<AppStateDto>("update_settings", { payload }),
  syncNow: () => invoke<void>("sync_now"),
  markAllDone: () => invoke<void>("mark_all_done"),
  testNotification: () => invoke<void>("test_notification"),
  hideToTray: () => invoke<void>("hide_to_tray"),
  quitApp: () => invoke<void>("quit_app"),
  onStateUpdated: (cb: (state: AppStateDto) => void): Promise<UnlistenFn> =>
    listen<AppStateDto>("state-updated", (ev) => cb(ev.payload)),
};

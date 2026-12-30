import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type AppTheme = "System" | "Dark" | "Light";
export type NotificationMode = "CustomToast" | "NativeOs" | "Both";

export interface AccountSummary {
  id: string;
  domain: string;
  base_url: string;
  username: string;
  display_name: string;
  is_oauth: boolean;
  enabled: boolean;
}

export interface NotificationItemDto {
  key: string;
  account_id: string;
  todo_id: number;
  project: string;
  reason: string;
  reason_code: string;
  target_ref: string;
  title: string;
  author: string;
  target_url: string;
  created_at: string;
  is_test: boolean;
}

export interface AppStateDto {
  accounts: AccountSummary[];
  notifications: NotificationItemDto[];
  poll_interval_secs: number;
  theme: AppTheme;
  desktop_notifications: boolean;
  notification_mode: NotificationMode;
  do_not_disturb: boolean;
  launch_at_login: boolean;
  saved_oauth_clients: Record<string, string>;
  unread_count: number;
  last_synced_at: string | null;
  has_sync_error: boolean;
  oauth_redirect_uri: string;
  oauth_scopes: string;
}

export interface UpdateSettingsPayload {
  poll_interval_secs?: number;
  theme?: AppTheme;
  desktop_notifications?: boolean;
  notification_mode?: NotificationMode;
  do_not_disturb?: boolean;
  launch_at_login?: boolean;
}

export interface UpdateInfoDto {
  available: boolean;
  current_version: string;
  version: string | null;
  body: string | null;
}

export interface UpdateProgressDto {
  downloaded: number;
  total: number | null;
  percent: number | null;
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
  markDone: (accountId: string, todoId: number) =>
    invoke<void>("mark_done", { accountId, todoId }),
  markAllDone: () => invoke<void>("mark_all_done"),
  testNotification: () => invoke<void>("test_notification"),
  resizeToastWindow: (height: number) =>
    invoke<void>("resize_toast_window", { height }),
  dismissToastWindow: () => invoke<void>("dismiss_toast_window"),
  hideToTray: () => invoke<void>("hide_to_tray"),
  checkUpdate: () => invoke<UpdateInfoDto>("check_update"),
  installUpdate: () => invoke<void>("install_update"),
  quitApp: () => invoke<void>("quit_app"),
  onStateUpdated: (cb: (state: AppStateDto) => void): Promise<UnlistenFn> =>
    listen<AppStateDto>("state-updated", (ev) => cb(ev.payload)),
  onPushToast: (cb: (item: NotificationItemDto) => void): Promise<UnlistenFn> =>
    listen<NotificationItemDto>("push-toast", (ev) => cb(ev.payload)),
  onUpdateAvailable: (cb: (info: UpdateInfoDto) => void): Promise<UnlistenFn> =>
    listen<UpdateInfoDto>("update-available", (ev) => cb(ev.payload)),
  onUpdateProgress: (
    cb: (progress: UpdateProgressDto) => void
  ): Promise<UnlistenFn> =>
    listen<UpdateProgressDto>("update-progress", (ev) => cb(ev.payload)),
};

export function resolveDarkMode(theme: AppTheme): boolean {
  if (theme === "Dark") return true;
  if (theme === "Light") return false;
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

export function formatRelativeTime(iso: string): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - new Date(iso).getTime()) / 1000));
  if (diffSec < 15) return "just now";
  if (diffSec < 60) return `${diffSec}s`;
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return `${mins}m`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h`;
  return `${Math.floor(hours / 24)}d`;
}

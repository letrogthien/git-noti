import {
  Bell,
  BellOff,
  Download,
  Loader2,
  Monitor,
  Moon,
  Plus,
  Power,
  Rocket,
  Sun,
  Trash2,
} from "lucide-react";
import {
  api,
  type AppStateDto,
  type AppTheme,
  type NotificationMode,
  type UpdateInfoDto,
} from "@/lib/tauri";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Separator } from "@/components/ui/separator";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";

interface SettingsViewProps {
  state: AppStateDto;
  onStateChange: (next: AppStateDto) => void;
  onAddAccount: () => void;
  onToast: (message: string, isError?: boolean) => void;
  updateInfo: UpdateInfoDto | null;
  checkingUpdate: boolean;
  updating: boolean;
  updatePercent: number | null;
  onCheckUpdate: () => void;
  onInstallUpdate: () => void;
}

const POLL_OPTIONS = [
  { secs: 15, label: "15s" },
  { secs: 30, label: "30s" },
  { secs: 60, label: "1m" },
  { secs: 120, label: "2m" },
  { secs: 300, label: "5m" },
];

const MODE_OPTIONS: { value: NotificationMode; label: string }[] = [
  { value: "CustomToast", label: "Custom" },
  { value: "NativeOs", label: "OS" },
  { value: "Both", label: "Both" },
];

const THEME_OPTIONS: { value: AppTheme; label: string; Icon: typeof Monitor }[] = [
  { value: "System", label: "Auto", Icon: Monitor },
  { value: "Dark", label: "Dark", Icon: Moon },
  { value: "Light", label: "Light", Icon: Sun },
];

function getInitials(name: string, username: string): string {
  const src = name.trim() || username.trim();
  const parts = src.split(/\s+/).filter(Boolean);
  if (parts.length >= 2) {
    return (parts[0][0] + parts[parts.length - 1][0]).toUpperCase();
  }
  return src.slice(0, 2).toUpperCase();
}

export function SettingsView({
  state,
  onStateChange,
  onAddAccount,
  onToast,
  updateInfo,
  checkingUpdate,
  updating,
  updatePercent,
  onCheckUpdate,
  onInstallUpdate,
}: SettingsViewProps) {
  const updateSetting = async (
    patch: Parameters<typeof api.updateSettings>[0]
  ) => {
    try {
      const next = await api.updateSettings(patch);
      onStateChange(next);
    } catch (e) {
      onToast(String(e), true);
    }
  };

  const handleToggleAccount = async (id: string, enabled: boolean) => {
    try {
      const next = await api.toggleAccount(id, enabled);
      onStateChange(next);
    } catch (e) {
      onToast(String(e), true);
    }
  };

  const handleRemoveAccount = async (id: string) => {
    try {
      const next = await api.removeAccount(id);
      onStateChange(next);
      onToast("Account removed");
    } catch (e) {
      onToast(String(e), true);
    }
  };

  return (
    <div className="flex flex-1 flex-col min-h-0">
      <div className="flex-1 overflow-y-auto px-3.5 py-3 space-y-3.5">
        {/* Accounts */}
        <section className="space-y-2">
          <div className="flex items-center justify-between">
            <h2 className="text-[10.5px] font-bold uppercase tracking-wider text-muted-foreground">
              GitLab Accounts
            </h2>
            <Button size="xs" className="h-6 px-2 text-[11px]" onClick={onAddAccount}>
              <Plus className="h-3 w-3" />
              Add
            </Button>
          </div>

          <div className="space-y-2">
            {state.accounts.map((acc) => (
              <div
                key={acc.id}
                className="flex items-center justify-between gap-2.5 rounded-xl border border-border bg-card px-3 py-2.5"
              >
                <div className="flex items-center gap-2.5 min-w-0">
                  <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-gradient-to-br from-orange-500 to-red-600 text-[11px] font-bold text-white shadow-sm">
                    {getInitials(acc.display_name, acc.username)}
                  </div>
                  <div className="min-w-0">
                    <div className="flex items-center gap-1.5">
                      <span className="truncate text-xs font-semibold">
                        @{acc.username}
                      </span>
                      <Badge variant="info" className="px-1.5 py-0 text-[9.5px]">
                        {acc.is_oauth ? "OAuth" : "PAT"}
                      </Badge>
                    </div>
                    <div className="flex items-center gap-1.5 text-[11px] text-muted-foreground mt-0.5">
                      <span
                        className={cn(
                          "h-1.5 w-1.5 rounded-full shrink-0",
                          acc.enabled ? "bg-emerald-500" : "bg-muted-foreground/40"
                        )}
                      />
                      <span className="truncate">
                        {acc.domain} · {acc.enabled ? "Connected" : "Paused"}
                      </span>
                    </div>
                  </div>
                </div>

                <div className="flex items-center gap-1.5 shrink-0">
                  <Switch
                    checked={acc.enabled}
                    onCheckedChange={(checked) =>
                      handleToggleAccount(acc.id, checked)
                    }
                  />
                  <Button
                    variant="ghost"
                    size="icon"
                    className="h-7 w-7 text-muted-foreground hover:text-destructive"
                    onClick={() => handleRemoveAccount(acc.id)}
                    title="Remove account"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </Button>
                </div>
              </div>
            ))}
          </div>
        </section>

        {/* Notifications & Sync */}
        <section className="space-y-2">
          <h2 className="text-[10.5px] font-bold uppercase tracking-wider text-muted-foreground">
            Notifications &amp; Sync
          </h2>

          <div className="rounded-xl border border-border bg-card px-3 py-2.5 space-y-2.5">
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs font-medium">Check every</span>
              <div className="inline-flex rounded-lg bg-muted p-0.5">
                {POLL_OPTIONS.map((opt) => {
                  const active = state.poll_interval_secs === opt.secs;
                  return (
                    <button
                      key={opt.secs}
                      type="button"
                      onClick={() =>
                        updateSetting({ poll_interval_secs: opt.secs })
                      }
                      className={cn(
                        "rounded-md px-2 py-0.5 text-[10.5px] font-semibold transition-all",
                        active
                          ? "bg-card text-foreground shadow-sm"
                          : "text-muted-foreground hover:text-foreground"
                      )}
                    >
                      {opt.label}
                    </button>
                  );
                })}
              </div>
            </div>

            <Separator />

            <div className="flex items-center justify-between gap-2">
              <div>
                <p className="text-xs font-medium">Alert style</p>
                <p className="text-[10.5px] text-muted-foreground">
                  Custom floating popup or OS native
                </p>
              </div>
              <div className="inline-flex rounded-lg bg-muted p-0.5">
                {MODE_OPTIONS.map((opt) => {
                  const active = state.notification_mode === opt.value;
                  return (
                    <button
                      key={opt.value}
                      type="button"
                      onClick={() =>
                        updateSetting({ notification_mode: opt.value })
                      }
                      className={cn(
                        "rounded-md px-2 py-0.5 text-[10.5px] font-semibold transition-all",
                        active
                          ? "bg-card text-foreground shadow-sm"
                          : "text-muted-foreground hover:text-foreground"
                      )}
                    >
                      {opt.label}
                    </button>
                  );
                })}
              </div>
            </div>

            <Separator />

            <div className="flex items-center justify-between gap-3">
              <div>
                <p className="text-xs font-medium">Notification popups</p>
                <p className="text-[10.5px] text-muted-foreground">
                  Alert on new items + catch up after reboot
                </p>
              </div>
              <Switch
                checked={state.desktop_notifications}
                onCheckedChange={(checked) =>
                  updateSetting({ desktop_notifications: checked })
                }
              />
            </div>

            <Separator />

            <div className="flex items-center justify-between gap-3">
              <div>
                <p className="flex items-center gap-1.5 text-xs font-medium">
                  <BellOff className="h-3.5 w-3.5 text-amber-500" />
                  Do Not Disturb
                </p>
                <p className="text-[10.5px] text-muted-foreground">
                  Pause popups while keeping tray synced
                </p>
              </div>
              <Switch
                checked={state.do_not_disturb}
                onCheckedChange={(checked) =>
                  updateSetting({ do_not_disturb: checked })
                }
              />
            </div>

            <Separator />

            <div className="flex items-center justify-between gap-3">
              <div>
                <p className="flex items-center gap-1.5 text-xs font-medium">
                  <Rocket className="h-3.5 w-3.5 text-primary" />
                  Launch at login
                </p>
                <p className="text-[10.5px] text-muted-foreground">
                  Start GitNoti automatically with your OS
                </p>
              </div>
              <Switch
                checked={state.launch_at_login}
                onCheckedChange={(checked) =>
                  updateSetting({ launch_at_login: checked })
                }
              />
            </div>
          </div>
        </section>

        {/* Quick Actions & Theme (System / Dark / Light) */}
        <div className="flex items-center justify-between gap-2">
          <Button
            variant="outline"
            size="xs"
            onClick={() => {
              api.testNotification();
              onToast("Sent test alert!");
            }}
          >
            <Bell className="h-3 w-3" />
            Test Alert
          </Button>

          <div className="inline-flex rounded-lg border border-border bg-muted p-0.5">
            {THEME_OPTIONS.map(({ value, label, Icon }) => {
              const active = state.theme === value;
              return (
                <button
                  key={value}
                  type="button"
                  onClick={() => updateSetting({ theme: value })}
                  title={`Theme: ${value}`}
                  className={cn(
                    "inline-flex items-center gap-1 rounded-md px-2 py-1 text-[10.5px] font-semibold transition-all",
                    active
                      ? "bg-card text-foreground shadow-sm"
                      : "text-muted-foreground hover:text-foreground"
                  )}
                >
                  <Icon className="h-3 w-3" />
                  {label}
                </button>
              );
            })}
          </div>
        </div>
      </div>

      {/* Footer */}
      <footer className="flex items-center justify-between gap-2 border-t border-border bg-card/70 px-3.5 py-2.5 text-[11px] text-muted-foreground">
        <div className="flex items-center gap-2 min-w-0">
          <span className="shrink-0">v0.4.8</span>
          {updateInfo?.available && updateInfo.version ? (
            <button
              type="button"
              disabled={updating}
              onClick={onInstallUpdate}
              className="inline-flex items-center gap-1 rounded-md bg-primary/15 px-1.5 py-0.5 text-[10.5px] font-semibold text-primary hover:bg-primary/25 disabled:opacity-60 transition-colors"
            >
              {updating ? (
                <Loader2 className="h-3 w-3 animate-spin" />
              ) : (
                <Download className="h-3 w-3" />
              )}
              {updating
                ? `${updatePercent ?? 0}%`
                : `Update v${updateInfo.version}`}
            </button>
          ) : (
            <button
              type="button"
              disabled={checkingUpdate}
              onClick={onCheckUpdate}
              className="inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[10.5px] font-medium text-muted-foreground hover:bg-accent hover:text-foreground disabled:opacity-60 transition-colors"
            >
              {checkingUpdate ? (
                <Loader2 className="h-3 w-3 animate-spin" />
              ) : (
                <Download className="h-3 w-3" />
              )}
              {checkingUpdate ? "Checking..." : "Check updates"}
            </button>
          )}
        </div>
        <Button
          variant="destructive"
          size="xs"
          onClick={() => api.quitApp()}
        >
          <Power className="h-3 w-3" />
          Quit
        </Button>
      </footer>
    </div>
  );
}

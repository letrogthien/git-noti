import {
  Bell,
  BellOff,
  CheckCheck,
  EyeOff,
  Moon,
  Plus,
  Power,
  RefreshCw,
  Sun,
  Trash2,
} from "lucide-react";
import { api, type AppStateDto, type AppTheme } from "@/lib/tauri";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/lib/utils";

interface SettingsViewProps {
  state: AppStateDto;
  onStateChange: (next: AppStateDto) => void;
  onAddAccount: () => void;
  onToast: (message: string, isError?: boolean) => void;
}

const POLL_OPTIONS = [
  { secs: 15, label: "15s" },
  { secs: 30, label: "30s" },
  { secs: 60, label: "1m" },
  { secs: 120, label: "2m" },
  { secs: 300, label: "5m" },
];

export function SettingsView({
  state,
  onStateChange,
  onAddAccount,
  onToast,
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

  const handleTheme = (theme: AppTheme) => {
    updateSetting({ theme });
  };

  return (
    <div className="flex h-screen flex-col">
      {/* Top Bar */}
      <header className="flex items-center justify-between border-b border-border bg-card/80 px-4 py-3 backdrop-blur">
        <div className="flex items-center gap-2.5">
          <div className="flex h-7 w-7 items-center justify-center rounded-lg bg-primary/15 text-primary">
            <Bell className="h-4 w-4" />
          </div>
          <span className="text-sm font-semibold tracking-tight">GitNoti</span>
          {state.unread_count > 0 ? (
            <Badge>{state.unread_count} unread</Badge>
          ) : (
            <Badge variant="success">Active in tray</Badge>
          )}
          {state.do_not_disturb && <Badge variant="warning">DND</Badge>}
        </div>

        <Button
          variant="outline"
          size="xs"
          onClick={() => api.hideToTray()}
          title="Hide window and keep running in system tray"
        >
          <EyeOff className="h-3.5 w-3.5" />
          Hide to Tray
        </Button>
      </header>

      {/* Main Content */}
      <main className="flex-1 overflow-y-auto p-4 space-y-3.5">
        {/* OS Notification Center Info Banner */}
        <div className="rounded-xl border border-primary/25 bg-primary/10 px-3.5 py-2.5">
          <p className="text-xs font-medium text-foreground">
            Native OS Notification Mode
          </p>
          <p className="mt-0.5 text-[11px] leading-relaxed text-muted-foreground">
            GitLab alerts are pushed straight to your OS Notification Center &
            System Tray. Closing this window keeps GitNoti running silently in
            the background — offline alerts catch up automatically on reboot.
          </p>
        </div>

        {/* Connected Accounts */}
        <Card>
          <CardHeader className="flex-row items-center justify-between space-y-0 pb-2">
            <div>
              <CardTitle>GitLab Accounts</CardTitle>
              <CardDescription>
                Monitor gitlab.com & self-hosted instances
              </CardDescription>
            </div>
            <Button size="xs" onClick={onAddAccount}>
              <Plus className="h-3.5 w-3.5" />
              Add Account
            </Button>
          </CardHeader>
          <CardContent className="space-y-2">
            {state.accounts.length === 0 ? (
              <p className="py-2 text-xs text-muted-foreground">
                No accounts connected yet.
              </p>
            ) : (
              state.accounts.map((acc) => (
                <div
                  key={acc.id}
                  className="flex items-center justify-between rounded-lg border border-border bg-muted/40 px-3 py-2"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <Switch
                      checked={acc.enabled}
                      onCheckedChange={(checked) =>
                        handleToggleAccount(acc.id, checked)
                      }
                    />
                    <div className="min-w-0">
                      <div className="flex items-center gap-1.5">
                        <span className="truncate text-xs font-semibold">
                          @{acc.username}
                        </span>
                        <Badge variant="info">
                          {acc.is_oauth ? "OAuth" : "PAT"}
                        </Badge>
                      </div>
                      <p className="truncate text-[11px] text-muted-foreground">
                        {acc.domain}
                      </p>
                    </div>
                  </div>
                  <Button
                    variant="ghost"
                    size="icon"
                    className="h-7 w-7 text-muted-foreground hover:text-destructive shrink-0"
                    onClick={() => handleRemoveAccount(acc.id)}
                    title="Remove account"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </Button>
                </div>
              ))
            )}
          </CardContent>
        </Card>

        {/* OS Notifications & Sync */}
        <Card>
          <CardHeader>
            <CardTitle>OS Notifications & Sync</CardTitle>
            <CardDescription>
              Background polling and desktop alert behavior
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-3.5">
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs text-muted-foreground">Check every</span>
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
                        "rounded-md px-2.5 py-1 text-[11px] font-medium transition-all",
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
                <p className="text-xs font-medium">Push OS notifications</p>
                <p className="text-[11px] text-muted-foreground">
                  Show native desktop alerts for new assignments & mentions
                </p>
              </div>
              <Switch
                checked={state.desktop_notifications}
                onCheckedChange={(checked) =>
                  updateSetting({ desktop_notifications: checked })
                }
              />
            </div>

            <div className="flex items-center justify-between gap-3">
              <div>
                <p className="flex items-center gap-1.5 text-xs font-medium">
                  <BellOff className="h-3.5 w-3.5 text-amber-500" />
                  Do Not Disturb
                </p>
                <p className="text-[11px] text-muted-foreground">
                  Pause popups while keeping your system tray synced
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

            <div className="flex flex-wrap items-center gap-2">
              <Button
                variant="outline"
                size="xs"
                onClick={() => {
                  api.testNotification();
                  onToast("Sent test OS notification!");
                }}
              >
                <Bell className="h-3.5 w-3.5" />
                Test Notification
              </Button>
              <Button
                variant="outline"
                size="xs"
                onClick={() => {
                  api.syncNow();
                  onToast("Syncing GitLab notifications…");
                }}
              >
                <RefreshCw className="h-3.5 w-3.5" />
                Sync Now
              </Button>
              {state.unread_count > 0 && (
                <Button
                  variant="outline"
                  size="xs"
                  onClick={() => {
                    api.markAllDone();
                    onToast("Marked all notifications as done");
                  }}
                >
                  <CheckCheck className="h-3.5 w-3.5" />
                  Mark All Done
                </Button>
              )}
            </div>
          </CardContent>
        </Card>

        {/* Appearance & Quit */}
        <Card>
          <CardContent className="flex items-center justify-between p-3.5">
            <div className="inline-flex rounded-lg bg-muted p-0.5">
              <button
                type="button"
                onClick={() => handleTheme("Dark")}
                className={cn(
                  "inline-flex items-center gap-1.5 rounded-md px-2.5 py-1 text-xs font-medium transition-all",
                  state.theme === "Dark"
                    ? "bg-card text-foreground shadow-sm"
                    : "text-muted-foreground hover:text-foreground"
                )}
              >
                <Moon className="h-3.5 w-3.5" />
                Dark
              </button>
              <button
                type="button"
                onClick={() => handleTheme("Light")}
                className={cn(
                  "inline-flex items-center gap-1.5 rounded-md px-2.5 py-1 text-xs font-medium transition-all",
                  state.theme === "Light"
                    ? "bg-card text-foreground shadow-sm"
                    : "text-muted-foreground hover:text-foreground"
                )}
              >
                <Sun className="h-3.5 w-3.5" />
                Light
              </button>
            </div>

            <Button
              variant="destructive"
              size="xs"
              onClick={() => api.quitApp()}
            >
              <Power className="h-3.5 w-3.5" />
              Quit GitNoti
            </Button>
          </CardContent>
        </Card>
      </main>
    </div>
  );
}

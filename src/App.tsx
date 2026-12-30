import { useEffect, useState } from "react";
import { Bell, BellOff, Download, Loader2, Minus, RefreshCw } from "lucide-react";
import { api, type AppStateDto, type UpdateInfoDto } from "@/lib/tauri";
import { useApplyTheme } from "@/lib/theme";
import { AuthView } from "@/components/AuthView";
import { InboxView } from "@/components/InboxView";
import { SettingsView } from "@/components/SettingsView";
import { cn } from "@/lib/utils";

type ActiveTab = "inbox" | "settings";

interface Toast {
  text: string;
  isError: boolean;
}

export function App() {
  const [state, setState] = useState<AppStateDto | null>(null);
  const [tab, setTab] = useState<ActiveTab>("inbox");
  const [addingAccount, setAddingAccount] = useState(false);
  const [toast, setToast] = useState<Toast | null>(null);
  const [syncing, setSyncing] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfoDto | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updating, setUpdating] = useState(false);
  const [updatePercent, setUpdatePercent] = useState<number | null>(null);

  useApplyTheme(state?.theme);

  const showToast = (text: string, isError = false) => {
    setToast({ text, isError });
  };

  useEffect(() => {
    if (!toast) return;
    const t = setTimeout(() => setToast(null), toast.isError ? 4000 : 2400);
    return () => clearTimeout(t);
  }, [toast]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        api.hideToTray().catch(() => {});
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let unlistenUpdate: (() => void) | undefined;
    let unlistenProgress: (() => void) | undefined;

    api.getState().then(setState).catch((e) => showToast(String(e), true));
    api
      .onStateUpdated((next) => {
        setState(next);
        setSyncing(false);
      })
      .then((fn) => {
        unlisten = fn;
      });
    api
      .onUpdateAvailable((info) => {
        setUpdateInfo(info);
      })
      .then((fn) => {
        unlistenUpdate = fn;
      });
    api
      .onUpdateProgress((p) => {
        setUpdatePercent(p.percent);
      })
      .then((fn) => {
        unlistenProgress = fn;
      });

    return () => {
      unlisten?.();
      unlistenUpdate?.();
      unlistenProgress?.();
    };
  }, []);

  const handleCheckUpdate = async () => {
    setCheckingUpdate(true);
    try {
      const info = await api.checkUpdate();
      setUpdateInfo(info);
      if (info.available && info.version) {
        showToast(`Update v${info.version} available!`);
      } else {
        showToast(`GitNoti v${info.current_version} is up to date`);
      }
    } catch (e) {
      showToast(String(e), true);
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleInstallUpdate = async () => {
    setUpdating(true);
    setUpdatePercent(0);
    try {
      await api.installUpdate();
    } catch (e) {
      setUpdating(false);
      setUpdatePercent(null);
      showToast(String(e), true);
    }
  };

  if (!state) {
    return (
      <div className="h-screen w-screen p-2 bg-transparent">
        <div className="flex h-full w-full items-center justify-center rounded-2xl border border-border bg-background text-muted-foreground shadow-2xl">
          <Loader2 className="h-5 w-5 animate-spin text-primary" />
        </div>
      </div>
    );
  }

  const showAuth = state.accounts.length === 0 || addingAccount;

  if (showAuth) {
    return (
      <div className="h-screen w-screen p-2 bg-transparent">
        <div className="h-full w-full overflow-hidden rounded-2xl border border-border bg-background text-foreground shadow-2xl">
          <AuthView
            state={state}
            canCancel={state.accounts.length > 0}
            onSuccess={(next, msg) => {
              setState(next);
              setAddingAccount(false);
              setTab("inbox");
              showToast(msg);
            }}
            onCancel={() => setAddingAccount(false)}
          />
        </div>
      </div>
    );
  }

  const handleToggleDnd = async () => {
    try {
      const next = await api.updateSettings({
        do_not_disturb: !state.do_not_disturb,
      });
      setState(next);
      showToast(next.do_not_disturb ? "Do Not Disturb enabled" : "Notifications resumed");
    } catch (e) {
      showToast(String(e), true);
    }
  };

  return (
    <div className="h-screen w-screen p-2 bg-transparent">
      <div className="relative flex h-full w-full flex-col overflow-hidden rounded-2xl border border-border bg-background text-foreground shadow-[0_24px_60px_rgba(0,0,0,0.55)]">
        {/* Custom Frameless Drag Bar */}
        <header
          data-tauri-drag-region
          className="flex items-center justify-between border-b border-border bg-card/90 px-3.5 py-2.5 backdrop-blur"
        >
        <div data-tauri-drag-region className="flex items-center gap-2">
          <span
            className={cn(
              "h-2 w-2 rounded-full",
              state.do_not_disturb
                ? "bg-muted-foreground/50"
                : state.has_sync_error
                  ? "bg-amber-400"
                  : "bg-primary shadow-[0_0_8px_hsl(var(--primary))]"
            )}
          />
          <span
            data-tauri-drag-region
            className="text-[13px] font-semibold tracking-tight"
          >
            GitNoti
          </span>
          {state.unread_count > 0 && (
            <span className="rounded-full bg-primary px-1.5 py-0 text-[10px] font-bold leading-4 text-primary-foreground">
              {state.unread_count}
            </span>
          )}
          {state.do_not_disturb && (
            <span className="rounded-md border border-amber-500/30 bg-amber-500/15 px-1.5 py-0 text-[9.5px] font-semibold leading-4 text-amber-600 dark:text-amber-300">
              DND
            </span>
          )}
        </div>

        <div className="flex items-center gap-0.5">
          <button
            type="button"
            onClick={() => {
              setSyncing(true);
              api.syncNow();
            }}
            title="Sync now"
            className="flex h-6 w-6 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground transition-colors"
          >
            <RefreshCw className={cn("h-3.5 w-3.5", syncing && "animate-spin")} />
          </button>
          <button
            type="button"
            onClick={handleToggleDnd}
            title={state.do_not_disturb ? "Disable Do Not Disturb" : "Enable Do Not Disturb"}
            className={cn(
              "flex h-6 w-6 items-center justify-center rounded-md transition-colors",
              state.do_not_disturb
                ? "bg-amber-500/15 text-amber-500 hover:bg-amber-500/25"
                : "text-muted-foreground hover:bg-accent hover:text-foreground"
            )}
          >
            {state.do_not_disturb ? (
              <BellOff className="h-3.5 w-3.5" />
            ) : (
              <Bell className="h-3.5 w-3.5" />
            )}
          </button>
          <button
            type="button"
            onClick={() => api.hideToTray()}
            title="Hide to System Tray"
            className="flex h-6 w-6 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground transition-colors"
          >
            <Minus className="h-3.5 w-3.5" />
          </button>
        </div>
      </header>

      {/* Auto-update Banner */}
      {updateInfo?.available && updateInfo.version && (
        <div className="flex items-center justify-between gap-2 border-b border-primary/25 bg-primary/10 px-3.5 py-1.5 text-[11px]">
          <span className="truncate font-medium text-foreground">
            {updating
              ? `Updating to v${updateInfo.version}${updatePercent !== null ? ` (${updatePercent}%)` : "..."}`
              : `GitNoti v${updateInfo.version} is available`}
          </span>
          <button
            type="button"
            disabled={updating}
            onClick={handleInstallUpdate}
            className="inline-flex shrink-0 items-center gap-1 rounded-md bg-primary px-2 py-0.5 text-[10.5px] font-semibold text-primary-foreground hover:bg-primary/90 disabled:opacity-60 transition-colors"
          >
            {updating ? (
              <Loader2 className="h-3 w-3 animate-spin" />
            ) : (
              <Download className="h-3 w-3" />
            )}
            {updating ? "Installing..." : "Update"}
          </button>
        </div>
      )}

      {/* Segmented Tab Bar */}
      <div className="border-b border-border px-3.5 py-2">
        <div className="grid grid-cols-2 rounded-lg bg-muted p-0.5">
          <button
            type="button"
            onClick={() => setTab("inbox")}
            className={cn(
              "rounded-md py-1 text-xs font-semibold transition-all",
              tab === "inbox"
                ? "bg-card text-foreground shadow-sm"
                : "text-muted-foreground hover:text-foreground"
            )}
          >
            Inbox{state.unread_count > 0 ? ` (${state.unread_count})` : ""}
          </button>
          <button
            type="button"
            onClick={() => setTab("settings")}
            className={cn(
              "rounded-md py-1 text-xs font-semibold transition-all",
              tab === "settings"
                ? "bg-card text-foreground shadow-sm"
                : "text-muted-foreground hover:text-foreground"
            )}
          >
            Accounts &amp; Settings
          </button>
        </div>
      </div>

      {/* Body */}
      {tab === "inbox" ? (
        <InboxView state={state} onToast={showToast} />
      ) : (
        <SettingsView
          state={state}
          onStateChange={setState}
          onAddAccount={() => setAddingAccount(true)}
          onToast={showToast}
          updateInfo={updateInfo}
          checkingUpdate={checkingUpdate}
          updating={updating}
          updatePercent={updatePercent}
          onCheckUpdate={handleCheckUpdate}
          onInstallUpdate={handleInstallUpdate}
        />
      )}

        {/* In-app Feedback Toast */}
        {toast && (
          <div
            className={cn(
              "absolute bottom-12 left-1/2 z-50 -translate-x-1/2 rounded-lg border px-3 py-1.5 text-[11.5px] font-medium shadow-lg backdrop-blur whitespace-nowrap",
              toast.isError
                ? "border-destructive/40 bg-destructive/15 text-destructive"
                : "border-border bg-card/95 text-foreground"
            )}
          >
            {toast.text}
          </div>
        )}
      </div>
    </div>
  );
}

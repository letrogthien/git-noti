import { Bell, Check, CheckCheck, CheckCircle2, RefreshCw } from "lucide-react";
import { api, formatRelativeTime, type AppStateDto } from "@/lib/tauri";
import { reasonBadgeClass, reasonDotClass } from "@/lib/theme";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface InboxViewProps {
  state: AppStateDto;
  onToast: (message: string, isError?: boolean) => void;
}

export function InboxView({ state, onToast }: InboxViewProps) {
  const { notifications } = state;

  return (
    <div className="flex flex-1 flex-col min-h-0">
      <div className="flex-1 overflow-y-auto px-3.5 py-2.5 space-y-2">
        {notifications.length === 0 ? (
          <div className="flex h-full flex-col items-center justify-center text-center py-10 px-4">
            <div className="flex h-11 w-11 items-center justify-center rounded-2xl bg-emerald-500/12 border border-emerald-500/25 text-emerald-500 mb-3">
              <CheckCircle2 className="h-5 w-5" />
            </div>
            <p className="text-sm font-semibold text-foreground">
              All caught up
            </p>
            <p className="mt-1 max-w-[260px] text-[11.5px] leading-relaxed text-muted-foreground">
              New GitLab mentions, assignments, and review requests will pop up
              automatically.
            </p>
            <div className="mt-4 flex items-center gap-2">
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
              <Button
                variant="ghost"
                size="xs"
                onClick={() => {
                  api.syncNow();
                  onToast("Syncing…");
                }}
              >
                <RefreshCw className="h-3 w-3" />
                Sync
              </Button>
            </div>
          </div>
        ) : (
          notifications.map((item) => (
            <div
              key={item.key}
              onClick={() => api.openExternalUrl(item.target_url)}
              className="group relative cursor-pointer rounded-xl border border-border bg-card px-3 py-2.5 transition-all hover:border-primary/35 hover:bg-accent/40"
            >
              <div className="flex items-center justify-between gap-2 mb-1">
                <div className="flex items-center gap-1.5 min-w-0">
                  <span
                    className={cn(
                      "h-1.5 w-1.5 rounded-full shrink-0",
                      reasonDotClass(item.reason_code)
                    )}
                  />
                  <span className="truncate text-[11px] font-semibold text-muted-foreground">
                    {item.project}
                  </span>
                  <span
                    className={cn(
                      "inline-flex items-center rounded border px-1.5 py-0 text-[10px] font-semibold shrink-0 leading-4",
                      reasonBadgeClass(item.reason_code)
                    )}
                  >
                    {item.reason}
                  </span>
                </div>
                <span className="text-[10.5px] text-muted-foreground shrink-0">
                  {formatRelativeTime(item.created_at)}
                </span>
              </div>

              <p className="pl-3 pr-7 text-[12.5px] font-medium leading-snug text-foreground line-clamp-2">
                <span className="mr-1.5 font-mono text-[11px] text-muted-foreground">
                  {item.target_ref}
                </span>
                {item.title}
              </p>

              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  api.markDone(item.account_id, item.todo_id);
                  onToast("Marked as done");
                }}
                title="Mark done"
                className="absolute right-2.5 bottom-2.5 flex h-6 w-6 items-center justify-center rounded-md border border-emerald-500/30 bg-emerald-500/15 text-emerald-600 dark:text-emerald-400 opacity-0 group-hover:opacity-100 hover:bg-emerald-500/25 transition-all"
              >
                <Check className="h-3.5 w-3.5" />
              </button>
            </div>
          ))
        )}
      </div>

      {/* Footer */}
      <footer className="flex items-center justify-between border-t border-border bg-card/70 px-3.5 py-2.5 text-[11px] text-muted-foreground">
        <span className="truncate">
          {state.has_sync_error ? (
            <span className="text-amber-500 font-medium">Sync error</span>
          ) : state.last_synced_at ? (
            `Synced ${formatRelativeTime(state.last_synced_at)} ago`
          ) : (
            "Syncing…"
          )}
          {" · "}
          {state.accounts.filter((a) => a.enabled).length} account
          {state.accounts.filter((a) => a.enabled).length === 1 ? "" : "s"}
        </span>

        {notifications.length > 0 && (
          <Button
            variant="outline"
            size="xs"
            onClick={() => {
              api.markAllDone();
              onToast("Marked all done");
            }}
          >
            <CheckCheck className="h-3 w-3" />
            Mark all done
          </Button>
        )}
      </footer>
    </div>
  );
}

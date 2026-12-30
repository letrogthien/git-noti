import { useCallback, useEffect, useState } from "react";
import { Check, ExternalLink, X } from "lucide-react";
import { api, type AppTheme, type NotificationItemDto } from "@/lib/tauri";
import { reasonBadgeClass, reasonDotClass, useApplyTheme } from "@/lib/theme";
import { cn } from "@/lib/utils";

const TOAST_DURATION_MS = 6500;

interface ActiveToast {
  item: NotificationItemDto;
  remainingMs: number;
  paused: boolean;
}

export function ToastOverlay() {
  const [theme, setTheme] = useState<AppTheme>("System");
  const [toasts, setToasts] = useState<ActiveToast[]>([]);

  useApplyTheme(theme);

  useEffect(() => {
    let unlistenState: (() => void) | undefined;
    let unlistenToast: (() => void) | undefined;

    api.getState().then((s) => setTheme(s.theme)).catch(() => {});
    api.onStateUpdated((s) => setTheme(s.theme)).then((fn) => {
      unlistenState = fn;
    });

    api
      .onPushToast((item) => {
        setToasts((prev) => {
          const filtered = prev.filter((t) => t.item.key !== item.key);
          return [
            { item, remainingMs: TOAST_DURATION_MS, paused: false },
            ...filtered,
          ].slice(0, 3);
        });
      })
      .then((fn) => {
        unlistenToast = fn;
      });

    return () => {
      unlistenState?.();
      unlistenToast?.();
    };
  }, []);

  const dismiss = useCallback((key: string) => {
    setToasts((prev) => {
      const next = prev.filter((t) => t.item.key !== key);
      if (next.length === 0) {
        api.dismissToastWindow().catch(() => {});
      }
      return next;
    });
  }, []);

  // Resize toast window to exact stack height + generous shadow margin so nothing clips
  useEffect(() => {
    if (toasts.length === 0) return;
    const height = toasts.length * 126 + 38;
    api.resizeToastWindow(height).catch(() => {});
  }, [toasts.length]);

  // Countdown timer for auto-dismiss (pauses on hover)
  useEffect(() => {
    if (toasts.length === 0) return;
    const interval = setInterval(() => {
      setToasts((prev) => {
        const next = prev
          .map((t) =>
            t.paused ? t : { ...t, remainingMs: t.remainingMs - 100 }
          )
          .filter((t) => t.remainingMs > 0);
        if (next.length === 0 && prev.length > 0) {
          api.dismissToastWindow().catch(() => {});
        }
        return next;
      });
    }, 100);
    return () => clearInterval(interval);
  }, [toasts.length]);

  const handleOpen = (item: NotificationItemDto) => {
    api.openExternalUrl(item.target_url).catch(() => {});
    dismiss(item.key);
  };

  const handleMarkDone = (item: NotificationItemDto) => {
    if (!item.is_test) {
      api.markDone(item.account_id, item.todo_id).catch(() => {});
    }
    dismiss(item.key);
  };

  if (toasts.length === 0) return null;

  return (
    <div className="flex flex-col gap-2.5 p-4 bg-transparent">
      {toasts.map(({ item, remainingMs }, idx) => {
        const pct = Math.max(
          0,
          Math.min(100, (remainingMs / TOAST_DURATION_MS) * 100)
        );
        return (
          <div
            key={item.key}
            onMouseEnter={() =>
              setToasts((prev) =>
                prev.map((t) =>
                  t.item.key === item.key ? { ...t, paused: true } : t
                )
              )
            }
            onMouseLeave={() =>
              setToasts((prev) =>
                prev.map((t) =>
                  t.item.key === item.key ? { ...t, paused: false } : t
                )
              )
            }
            className={cn(
              "animate-toast-in relative overflow-hidden rounded-xl border bg-card text-card-foreground transition-opacity",
              idx === 0
                ? "border-border shadow-[0_8px_22px_rgba(0,0,0,0.28)] dark:border-white/15 dark:shadow-[0_10px_28px_rgba(0,0,0,0.55)]"
                : "border-border/80 opacity-95 shadow-[0_6px_16px_rgba(0,0,0,0.2)] dark:shadow-[0_8px_20px_rgba(0,0,0,0.45)]"
            )}
          >
            {/* Subtle left accent bar */}
            <div className="absolute inset-y-0 left-0 w-[3px] bg-primary" />

            <div
              onClick={() => handleOpen(item)}
              className="cursor-pointer pl-4 pr-3 pt-2.5 pb-2.5 hover:bg-accent/35 transition-colors"
            >
              {/* Top row: project + reason badge + dismiss */}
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
                      "inline-flex items-center rounded border px-1.5 py-0 text-[9.5px] font-semibold leading-4 shrink-0",
                      reasonBadgeClass(item.reason_code)
                    )}
                  >
                    {item.reason}
                  </span>
                </div>
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    dismiss(item.key);
                  }}
                  className="rounded p-0.5 text-muted-foreground hover:bg-accent hover:text-foreground transition-colors"
                  title="Dismiss"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              </div>

              {/* Title */}
              <p className="text-[12.5px] font-semibold leading-snug text-foreground line-clamp-2 mb-2">
                <span className="mr-1.5 font-mono text-[11px] font-normal text-muted-foreground">
                  {item.target_ref}
                </span>
                {item.title}
              </p>

              {/* Bottom row: author + compact actions */}
              <div className="flex items-center justify-between gap-2">
                <span className="truncate text-[11px] text-muted-foreground">
                  @{item.author}
                </span>
                <div className="flex items-center gap-1.5 shrink-0">
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      handleMarkDone(item);
                    }}
                    className="inline-flex items-center gap-1 rounded-md border border-emerald-500/30 bg-emerald-500/12 px-2 py-0.5 text-[10.5px] font-semibold text-emerald-600 dark:text-emerald-400 hover:bg-emerald-500/20 transition-colors"
                  >
                    <Check className="h-3 w-3" />
                    Done
                  </button>
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      handleOpen(item);
                    }}
                    className="inline-flex items-center gap-1 rounded-md bg-primary px-2 py-0.5 text-[10.5px] font-semibold text-primary-foreground hover:bg-primary/90 transition-colors"
                  >
                    Open
                    <ExternalLink className="h-2.5 w-2.5" />
                  </button>
                </div>
              </div>
            </div>

            {/* Razor-thin auto-dismiss progress bar */}
            <div className="h-[2px] w-full bg-muted/60">
              <div
                className="h-full bg-primary transition-[width] duration-100 ease-linear"
                style={{ width: `${pct}%` }}
              />
            </div>
          </div>
        );
      })}
    </div>
  );
}

import { useEffect } from "react";
import { resolveDarkMode, type AppTheme } from "./tauri";

export function useApplyTheme(theme: AppTheme | undefined) {
  useEffect(() => {
    const mode = theme ?? "System";
    const apply = () => {
      const dark = resolveDarkMode(mode);
      document.documentElement.classList.toggle("dark", dark);
    };
    apply();

    if (mode !== "System") return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    mq.addEventListener("change", apply);
    return () => mq.removeEventListener("change", apply);
  }, [theme]);
}

export function reasonBadgeClass(reasonCode: string): string {
  switch (reasonCode) {
    case "review_requested":
    case "approval_required":
      return "border-indigo-500/30 bg-indigo-500/15 text-indigo-600 dark:text-indigo-300";
    case "mentioned":
    case "directly_addressed":
      return "border-sky-500/30 bg-sky-500/15 text-sky-600 dark:text-sky-300";
    case "assigned":
      return "border-orange-500/30 bg-orange-500/15 text-orange-600 dark:text-orange-300";
    case "build_failed":
    case "unmergeable":
    case "merge_train_removed":
      return "border-rose-500/30 bg-rose-500/15 text-rose-600 dark:text-rose-300";
    default:
      return "border-border bg-secondary text-secondary-foreground";
  }
}

export function reasonDotClass(reasonCode: string): string {
  switch (reasonCode) {
    case "review_requested":
    case "approval_required":
      return "bg-indigo-400";
    case "mentioned":
    case "directly_addressed":
      return "bg-sky-400";
    case "build_failed":
    case "unmergeable":
      return "bg-rose-400";
    default:
      return "bg-primary";
  }
}

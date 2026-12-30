import { useEffect, useState } from "react";
import { Loader2 } from "lucide-react";
import { api, type AppStateDto } from "@/lib/tauri";
import { AuthView } from "@/components/AuthView";
import { SettingsView } from "@/components/SettingsView";
import { cn } from "@/lib/utils";

interface Toast {
  text: string;
  isError: boolean;
}

export function App() {
  const [state, setState] = useState<AppStateDto | null>(null);
  const [addingAccount, setAddingAccount] = useState(false);
  const [toast, setToast] = useState<Toast | null>(null);

  const showToast = (text: string, isError = false) => {
    setToast({ text, isError });
  };

  useEffect(() => {
    if (!toast) return;
    const t = setTimeout(() => setToast(null), toast.isError ? 4500 : 2800);
    return () => clearTimeout(t);
  }, [toast]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    api.getState().then(setState).catch((e) => showToast(String(e), true));
    api.onStateUpdated((next) => setState(next)).then((fn) => {
      unlisten = fn;
    });

    return () => {
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    const root = document.documentElement;
    if (state?.theme === "Light") {
      root.classList.remove("dark");
    } else {
      root.classList.add("dark");
    }
  }, [state?.theme]);

  if (!state) {
    return (
      <div className="flex h-screen items-center justify-center bg-background text-muted-foreground">
        <Loader2 className="h-5 w-5 animate-spin text-primary" />
      </div>
    );
  }

  const showAuth = state.accounts.length === 0 || addingAccount;

  return (
    <div className="min-h-screen bg-background text-foreground">
      {showAuth ? (
        <AuthView
          state={state}
          canCancel={state.accounts.length > 0}
          onSuccess={(next, msg) => {
            setState(next);
            setAddingAccount(false);
            showToast(msg);
          }}
          onCancel={() => setAddingAccount(false)}
        />
      ) : (
        <SettingsView
          state={state}
          onStateChange={setState}
          onAddAccount={() => setAddingAccount(true)}
          onToast={showToast}
        />
      )}

      {toast && (
        <div
          className={cn(
            "fixed bottom-3 left-1/2 z-50 -translate-x-1/2 rounded-lg border px-3.5 py-2 text-xs font-medium shadow-lg backdrop-blur transition-all",
            toast.isError
              ? "border-destructive/40 bg-destructive/15 text-destructive"
              : "border-border bg-card/95 text-foreground"
          )}
        >
          {toast.text}
        </div>
      )}
    </div>
  );
}

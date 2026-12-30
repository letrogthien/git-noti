import { useEffect, useState } from "react";
import {
  ArrowLeft,
  Bell,
  Check,
  Copy,
  ExternalLink,
  Globe,
  KeyRound,
  Loader2,
  Minus,
  ShieldCheck,
} from "lucide-react";
import { api, type AppStateDto } from "@/lib/tauri";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Separator } from "@/components/ui/separator";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

interface AuthViewProps {
  state: AppStateDto;
  canCancel: boolean;
  onSuccess: (next: AppStateDto, message: string) => void;
  onCancel: () => void;
}

export function AuthView({
  state,
  canCancel,
  onSuccess,
  onCancel,
}: AuthViewProps) {
  const [domain, setDomain] = useState("gitlab.com");
  const [normalizedBase, setNormalizedBase] = useState<string | null>(
    "https://gitlab.com"
  );
  const [clientId, setClientId] = useState(
    state.saved_oauth_clients["gitlab.com"] ?? ""
  );
  const [clientSecret, setClientSecret] = useState("");
  const [showSecret, setShowSecret] = useState(false);
  const [pat, setPat] = useState("");
  const [loading, setLoading] = useState(false);
  const [statusText, setStatusText] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [copiedUri, setCopiedUri] = useState(false);

  useEffect(() => {
    let active = true;
    if (!domain.trim()) {
      setNormalizedBase(null);
      return;
    }
    api
      .normalizeDomain(domain)
      .then(([base, normDomain]) => {
        if (!active) return;
        setNormalizedBase(base);
        const saved = state.saved_oauth_clients[normDomain];
        if (saved && !clientId) {
          setClientId(saved);
        }
      })
      .catch(() => {
        if (active) setNormalizedBase(null);
      });
    return () => {
      active = false;
    };
  }, [domain, state.saved_oauth_clients]);

  const handleCopyUri = async () => {
    await navigator.clipboard.writeText(state.oauth_redirect_uri);
    setCopiedUri(true);
    setTimeout(() => setCopiedUri(false), 1800);
  };

  const handleOAuth = async () => {
    setError(null);
    setLoading(true);
    setStatusText("Opened browser — waiting for GitLab authorization…");
    try {
      const next = await api.startOAuth(
        domain,
        clientId,
        showSecret && clientSecret.trim() ? clientSecret : undefined
      );
      onSuccess(next, "Connected via GitLab OAuth!");
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
      setStatusText(null);
    }
  };

  const handlePat = async () => {
    setError(null);
    setLoading(true);
    setStatusText("Verifying token with GitLab…");
    try {
      const next = await api.connectPat(domain, pat);
      setPat("");
      onSuccess(next, "Connected GitLab account!");
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
      setStatusText(null);
    }
  };

  return (
    <div className="flex h-screen flex-col bg-background">
      {/* Custom Frameless Drag Header */}
      <header
        data-tauri-drag-region
        className="flex items-center justify-between border-b border-border bg-card/85 px-3.5 py-2.5"
      >
        <div data-tauri-drag-region className="flex items-center gap-2">
          <span className="h-2 w-2 rounded-full bg-primary shadow-[0_0_8px_hsl(var(--primary))]" />
          <span className="text-xs font-semibold tracking-tight">
            GitNoti · Connect GitLab
          </span>
        </div>
        <div className="flex items-center gap-1">
          {canCancel && (
            <Button
              variant="ghost"
              size="xs"
              className="h-6 px-2 text-[11px]"
              onClick={onCancel}
              disabled={loading}
            >
              <ArrowLeft className="h-3 w-3" />
              Back
            </Button>
          )}
          <Button
            variant="ghost"
            size="icon"
            className="h-6 w-6 text-muted-foreground"
            onClick={() => api.hideToTray()}
            title="Hide to Tray"
          >
            <Minus className="h-3.5 w-3.5" />
          </Button>
        </div>
      </header>

      <div className="flex-1 overflow-y-auto p-4 space-y-3.5">
        <div className="flex items-center gap-3">
          <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-primary/15 border border-primary/30 text-primary">
            <Bell className="h-5 w-5" />
          </div>
          <div>
            <h1 className="text-sm font-semibold tracking-tight">
              Connect your GitLab instance
            </h1>
            <p className="text-[11px] text-muted-foreground">
              Supports gitlab.com and self-hosted domains
            </p>
          </div>
        </div>

        <div className="rounded-xl border border-border bg-card p-3.5 space-y-3.5">
          {/* Domain Step */}
          <div className="space-y-1.5">
            <div className="flex items-center justify-between">
              <label className="flex items-center gap-1.5 text-[10.5px] font-bold uppercase tracking-wider text-muted-foreground">
                <Globe className="h-3 w-3" />
                1. GitLab Domain
              </label>
              <button
                type="button"
                onClick={() => {
                  setDomain("gitlab.com");
                  if (state.saved_oauth_clients["gitlab.com"]) {
                    setClientId(state.saved_oauth_clients["gitlab.com"]);
                  }
                }}
                className="rounded-md bg-secondary px-2 py-0.5 text-[10.5px] font-medium text-secondary-foreground hover:bg-secondary/80"
              >
                gitlab.com
              </button>
            </div>
            <Input
              value={domain}
              onChange={(e) => setDomain(e.target.value)}
              placeholder="gitlab.com or git.company.com"
              disabled={loading}
            />
            <p className="text-[11px] text-muted-foreground">
              {normalizedBase ? (
                <>
                  Endpoint:{" "}
                  <span className="font-mono text-foreground/85">
                    {normalizedBase}
                  </span>
                </>
              ) : (
                <span className="text-amber-500">Enter a valid GitLab hostname</span>
              )}
            </p>
          </div>

          <Separator />

          {/* Auth Step */}
          <div className="space-y-2">
            <label className="text-[10.5px] font-bold uppercase tracking-wider text-muted-foreground">
              2. Authentication
            </label>

            <Tabs defaultValue="oauth">
              <TabsList>
                <TabsTrigger value="oauth" className="gap-1.5">
                  <ShieldCheck className="h-3.5 w-3.5" />
                  OAuth 2.0
                </TabsTrigger>
                <TabsTrigger value="pat" className="gap-1.5">
                  <KeyRound className="h-3.5 w-3.5" />
                  Access Token
                </TabsTrigger>
              </TabsList>

              <TabsContent value="oauth" className="space-y-2.5">
                <div className="rounded-lg border border-border bg-muted/50 p-2.5 space-y-1.5">
                  <div className="flex items-center justify-between">
                    <span className="text-[11px] font-medium">
                      One-time OAuth App
                    </span>
                    {normalizedBase && (
                      <button
                        type="button"
                        onClick={() =>
                          api.openExternalUrl(
                            `${normalizedBase}/-/user_settings/applications`
                          )
                        }
                        className="inline-flex items-center gap-1 text-[11px] font-medium text-primary hover:underline"
                      >
                        GitLab Settings
                        <ExternalLink className="h-3 w-3" />
                      </button>
                    )}
                  </div>
                  <p className="text-[10.5px] text-muted-foreground">
                    Scopes: <code>{state.oauth_scopes}</code> · Uncheck{" "}
                    <strong>Confidential</strong>
                  </p>
                  <div className="flex items-center justify-between gap-2 rounded-md border border-border bg-background px-2 py-1">
                    <code className="truncate text-[10.5px] text-primary">
                      {state.oauth_redirect_uri}
                    </code>
                    <Button
                      variant="ghost"
                      size="xs"
                      type="button"
                      onClick={handleCopyUri}
                      className="h-5 px-1.5 shrink-0"
                    >
                      {copiedUri ? (
                        <Check className="h-3 w-3 text-emerald-500" />
                      ) : (
                        <Copy className="h-3 w-3" />
                      )}
                    </Button>
                  </div>
                </div>

                <Input
                  value={clientId}
                  onChange={(e) => setClientId(e.target.value)}
                  placeholder="Application ID (Client ID)"
                  disabled={loading}
                />

                <label className="flex items-center gap-2 text-[11px] text-muted-foreground cursor-pointer">
                  <input
                    type="checkbox"
                    checked={showSecret}
                    onChange={(e) => setShowSecret(e.target.checked)}
                    className="rounded border-input accent-primary"
                  />
                  Confidential app (optional Client Secret)
                </label>

                {showSecret && (
                  <Input
                    type="password"
                    value={clientSecret}
                    onChange={(e) => setClientSecret(e.target.value)}
                    placeholder="Client Secret"
                    disabled={loading}
                  />
                )}

                <Button
                  className="w-full"
                  disabled={!normalizedBase || !clientId.trim() || loading}
                  onClick={handleOAuth}
                >
                  {loading ? (
                    <>
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      Waiting for GitLab…
                    </>
                  ) : (
                    <>
                      Continue with GitLab OAuth
                      <ExternalLink className="h-3.5 w-3.5" />
                    </>
                  )}
                </Button>
              </TabsContent>

              <TabsContent value="pat" className="space-y-2.5">
                {normalizedBase && (
                  <button
                    type="button"
                    onClick={() =>
                      api.openExternalUrl(
                        `${normalizedBase}/-/user_settings/personal_access_tokens?name=GitNoti&scopes=api,read_user`
                      )
                    }
                    className="inline-flex items-center gap-1 text-xs font-medium text-primary hover:underline"
                  >
                    Create Personal Access Token on GitLab
                    <ExternalLink className="h-3 w-3" />
                  </button>
                )}

                <Input
                  type="password"
                  value={pat}
                  onChange={(e) => setPat(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" && normalizedBase && pat.trim()) {
                      handlePat();
                    }
                  }}
                  placeholder="glpat-xxxxxxxxxxxxxxxxxxxx"
                  disabled={loading}
                />

                <Button
                  className="w-full"
                  disabled={!normalizedBase || !pat.trim() || loading}
                  onClick={handlePat}
                >
                  {loading ? (
                    <>
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      Connecting…
                    </>
                  ) : (
                    "Connect Account"
                  )}
                </Button>
              </TabsContent>
            </Tabs>
          </div>

          {statusText && (
            <div className="flex items-center gap-2 text-xs text-muted-foreground">
              <Loader2 className="h-3.5 w-3.5 animate-spin text-primary" />
              {statusText}
            </div>
          )}

          {error && (
            <div className="rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-xs text-destructive">
              {error}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
// An Aratu account is a MusiMind account: the same e-mail and password open
// both, and the pieces saved in one are in the other. This talks to
// MusiMind's API, served under /api beside the editor: signing in and up
// (with e-mail and password, or with Google), keeping the session (an access
// token that lasts minutes, and a refresh token that lives in an HttpOnly
// cookie the API sets: this code never sees it, the browser sends it to
// /api/auth beside the page), and the pieces.
// Without that API (a copy of the editor served elsewhere), there is no
// account, and everything is kept in this browser as before.

import type { Lang } from "./i18n";

export interface User {
  email: string;
  name?: string;
}

interface Stored {
  token: string;
  /** Only a session from before the refresh token moved to the cookie has
   * one here; it is traded for the cookie at the first refresh. */
  refresh?: string;
  user: User;
}

/** A first sign-in with Google, waiting for what MusiMind asks of everyone
 * who makes an account: the terms and the date of birth (a guardian, under
 * 18). Kept in memory only: a reload starts over. */
export interface PendingSignUp {
  email: string;
  name?: string;
  /** Google's proof, through MusiMind's sign-in service. */
  accessToken: string;
}

/** What `finishGoogle` found when the page came back from Google. */
export type GoogleResult = "none" | "in" | "signup" | "failed";

/** A piece in the list: no code. */
export interface PieceSummary {
  id: number;
  titulo: string;
  idioma: Lang;
  publico: boolean;
  /** Bytes of code. */
  tamanho: number;
  criado_em: string;
  atualizado_em: string;
}

export interface Piece {
  obra: { id: number; titulo: string; idioma: Lang; publico: boolean; eh_dono: boolean; atualizado_em: string };
  codigo: string;
}

export interface Version {
  numero: number;
  titulo: string;
  tamanho: number;
  criado_em: string;
}

/** What signing up asks for, as MusiMind asks it (the LGPD's terms and,
 * under 18, a guardian). */
export interface SignUp {
  name: string;
  email: string;
  password: string;
  /** YYYY-MM-DD. */
  birthDate: string;
  guardian?: { nome: string; email: string };
  acceptTerms: true;
}

/** An answer the API refused, with its status and its message. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    message: string,
    readonly details?: unknown,
  ) {
    super(message);
  }
}

const KEY = "aratu.session";
/** Where the Google trip's secret waits (this tab only) while the page is away. */
const PKCE = "aratu.pkce";
/** MusiMind's sign-in service (Supabase GoTrue); another one can be set in
 * this browser (`aratu.auth`) to try a local copy. */
const AUTH = "https://api.musimind.com.br/auth/v1";
const LOCALE: Record<Lang, string> = { pt: "pt-BR", es: "es-ES", en: "en-US" };

function load(): Stored | null {
  try {
    const raw = localStorage.getItem(KEY);
    const s = raw ? (JSON.parse(raw) as Stored) : null;
    return s?.token ? s : null;
  } catch {
    return null;
  }
}

function keep(s: Stored | null): void {
  try {
    if (s) localStorage.setItem(KEY, JSON.stringify(s));
    else localStorage.removeItem(KEY);
  } catch {
    // A private window: the session lasts as long as the page.
  }
}

/** Whether someone is under 18 on `today`, born on `birth` (YYYY-MM-DD). */
export function isMinor(birth: string, today = new Date()): boolean {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(birth);
  if (!m) return false;
  const [y, mo, d] = [Number(m[1]), Number(m[2]), Number(m[3])];
  let age = today.getUTCFullYear() - y;
  if (today.getUTCMonth() + 1 < mo || (today.getUTCMonth() + 1 === mo && today.getUTCDate() < d)) age--;
  return age < 18;
}

export class Account {
  private session: Stored | null = load();
  private refreshing: Promise<boolean> | null = null;
  private listeners = new Set<() => void>();
  private available: Promise<boolean> | null = null;
  /** Set when a Google sign-in needs the terms and the birth date. */
  pending: PendingSignUp | null = null;

  constructor(
    /** Where MusiMind's API answers: "/api" beside the editor, or another
     * address set in this browser (`aratu.api`) to try a local copy. */
    readonly base: string,
    private readonly lang: () => Lang,
  ) {
    // Another tab signed in or out: this one follows.
    window.addEventListener("storage", (e) => {
      if (e.key !== KEY) return;
      this.session = load();
      this.changed();
    });
  }

  /** The account's address, from this browser's setting or beside the page. */
  static base(): string {
    try {
      return localStorage.getItem("aratu.api") || "api";
    } catch {
      return "api";
    }
  }

  get user(): User | null {
    return this.session?.user ?? null;
  }

  onChange(f: () => void): () => void {
    this.listeners.add(f);
    return () => this.listeners.delete(f);
  }

  private changed(): void {
    for (const f of this.listeners) f();
  }

  /** Whether MusiMind's API is there: it answers a question without a
   * session with its own refusal, in JSON. Asked once. */
  isAvailable(): Promise<boolean> {
    this.available ??= fetch(this.url("/auth/me"), { headers: { Accept: "application/json" } })
      .then((r) => (r.headers.get("content-type") ?? "").includes("json"))
      .catch(() => false);
    return this.available;
  }

  private url(path: string): string {
    return `${this.base.replace(/\/$/, "")}${path}`;
  }

  private async send(method: string, path: string, body?: unknown, token?: string): Promise<Response> {
    const headers: Record<string, string> = { Accept: "application/json", "Accept-Language": LOCALE[this.lang()] };
    if (body !== undefined) headers["Content-Type"] = "application/json";
    if (token) headers.Authorization = `Bearer ${token}`;
    return fetch(this.url(path), {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
      // The refresh cookie rides along beside the page; a copy of the API
      // at another address is a trial, and asks for it.
      credentials: /^https?:/.test(this.base) ? "include" : "same-origin",
    });
  }

  private async read<T>(r: Response): Promise<T> {
    const data = (await r.json().catch(() => ({}))) as { error?: string; details?: unknown };
    if (!r.ok) throw new ApiError(r.status, data.error ?? `HTTP ${r.status}`, data.details);
    return data as T;
  }

  /** A request with the session: when the access token has run out, the
   * refresh token is traded for a new pair once, and the request goes again. */
  private async call<T>(method: string, path: string, body?: unknown): Promise<T> {
    const s = this.session;
    if (!s) throw new ApiError(401, "signed out");
    let r = await this.send(method, path, body, s.token);
    if (r.status === 401 && (await this.refresh(s))) {
      r = await this.send(method, path, body, this.session?.token);
    }
    if (r.status === 401) this.drop();
    return this.read<T>(r);
  }

  /** Trades the refresh cookie for a new access token; one trade at a time,
   * since a refresh token is good once. False when the session is over. */
  private refresh(used: Stored): Promise<boolean> {
    // Another request (or another tab) already got a newer token.
    if (this.session && this.session.token !== used.token) return Promise.resolve(true);
    this.refreshing ??= (async () => {
      try {
        const r = await this.send("POST", "/auth/refresh", used.refresh ? { refresh_token: used.refresh } : {});
        if (!r.ok) return false;
        const data = (await r.json()) as { token: string };
        this.session = { token: data.token, user: used.user };
        keep(this.session);
        return true;
      } catch {
        return false;
      } finally {
        this.refreshing = null;
      }
    })();
    return this.refreshing;
  }

  private drop(): void {
    this.session = null;
    keep(null);
    this.changed();
  }

  private start(data: { token: string; user: { email?: string; name?: string } }): void {
    this.pending = null;
    this.session = {
      token: data.token,
      user: { email: data.user.email ?? "", name: data.user.name ?? undefined },
    };
    keep(this.session);
    this.changed();
  }

  async signIn(email: string, password: string): Promise<void> {
    const r = await this.send("POST", "/auth/login", { email, password });
    this.start(await this.read(r));
  }

  async signUp(f: SignUp): Promise<void> {
    const r = await this.send("POST", "/auth/register", {
      name: f.name,
      email: f.email,
      password: f.password,
      dataNascimento: f.birthDate,
      responsavel: f.guardian,
      aceiteTermos: f.acceptTerms,
    });
    this.start(await this.read(r));
  }

  // Signing in with Google. The browser goes to MusiMind's sign-in service,
  // which sends it on to Google and back to this page with a one-time code in
  // the address (PKCE: the code is useless without the secret this tab kept).
  // The API trades the code for the session, so no key is needed here.

  private authBase(): string {
    try {
      return (localStorage.getItem("aratu.auth") || AUTH).replace(/\/$/, "");
    } catch {
      return AUTH;
    }
  }

  /** Goes to Google. Never returns when it works. */
  async startGoogle(): Promise<void> {
    const bytes = crypto.getRandomValues(new Uint8Array(32));
    const verifier = b64url(bytes);
    const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(verifier));
    const back = `${location.origin}${location.pathname}`;
    try {
      // The hash (a shared link, a screen) comes back with the person.
      sessionStorage.setItem(PKCE, JSON.stringify({ verifier, hash: location.hash }));
    } catch {
      throw new ApiError(0, "storage");
    }
    const q = new URLSearchParams({
      provider: "google",
      redirect_to: back,
      code_challenge: b64url(new Uint8Array(digest)),
      code_challenge_method: "s256",
    });
    location.assign(`${this.authBase()}/authorize?${q}`);
  }

  /** The page was opened by the way back from Google (a `code` in the
   * address and a secret kept by `startGoogle`): trades it for the session.
   * "signup" means a first Google sign-in, which still has to give the terms
   * and the birth date (`pending`, then `completeGoogle`). */
  async finishGoogle(): Promise<GoogleResult> {
    const q = new URLSearchParams(location.search);
    const kept = keptTrip();
    const code = q.get("code");
    const refused = q.has("error") || q.has("error_code");
    if (!kept || (!code && !refused)) return "none";
    try {
      sessionStorage.removeItem(PKCE);
    } catch {
      // Nothing to remove.
    }
    // The code, and Google's complaints, leave the address; the hash returns.
    for (const k of ["code", "error", "error_code", "error_description"]) q.delete(k);
    const rest = q.toString();
    history.replaceState(null, "", `${location.pathname}${rest ? `?${rest}` : ""}${kept.hash || ""}`);
    if (!code) return "failed";
    try {
      const r = await this.send("POST", "/auth/social", { code, code_verifier: kept.verifier, exigir_cadastro: true });
      return this.afterSocial(r);
    } catch {
      return "failed";
    }
  }

  /** The terms and the birth date a first Google sign-in owes. */
  async completeGoogle(f: { birthDate: string; guardian?: { nome: string; email: string } }): Promise<void> {
    const p = this.pending;
    if (!p) throw new ApiError(401, "no sign-in waiting");
    const r = await this.send("POST", "/auth/social", {
      access_token: p.accessToken,
      exigir_cadastro: true,
      aceiteTermos: true,
      dataNascimento: f.birthDate,
      responsavel: f.guardian,
    });
    const result = await this.afterSocial(r);
    if (result !== "in") throw new ApiError(r.status, "sign-up incomplete");
  }

  /** Leaves the sign-in that was waiting. */
  cancelGoogle(): void {
    this.pending = null;
    this.changed();
  }

  private async afterSocial(r: Response): Promise<GoogleResult> {
    if (r.status === 428) {
      const d = (await r.json()) as { access_token?: string; email?: string; name?: string };
      if (!d.access_token) return "failed";
      this.pending = { accessToken: d.access_token, email: d.email ?? "", name: d.name };
      this.changed();
      return "signup";
    }
    const data = await this.read<{ token: string; user: { email?: string; name?: string } }>(r);
    this.start(data);
    return "in";
  }

  async signOut(): Promise<void> {
    const s = this.session;
    this.drop();
    // The API revokes the cookie's token and clears the cookie.
    if (s) await this.send("POST", "/auth/logout", s.refresh ? { refresh_token: s.refresh } : {}).catch(() => {});
  }

  // The pieces (MusiMind's /aratu/obras).

  list(): Promise<{ obras: PieceSummary[]; proximo_cursor: string | null }> {
    return this.call("GET", "/aratu/obras?limite=100");
  }

  get(id: number): Promise<Piece> {
    return this.call("GET", `/aratu/obras/${id}`);
  }

  /** Saves a piece: a new one without `id`. A draft saved as one types
   * keeps no version; `version` keeps one, to come back to. */
  save(p: {
    id: number | null;
    title: string;
    code: string;
    lang: Lang;
    aratu?: string;
    version?: boolean;
  }): Promise<{ id: number; atualizado_em: string; versao: number | null }> {
    return this.call("POST", "/aratu/obras", {
      obra_id: p.id,
      titulo: p.title,
      codigo: p.code,
      idioma: p.lang,
      versao_aratu: p.aratu ?? null,
      criar_versao: p.version ?? false,
    });
  }

  rename(id: number, title: string): Promise<{ ok: true; titulo: string }> {
    return this.call("PATCH", `/aratu/obras/${id}`, { titulo: title });
  }

  remove(id: number): Promise<{ ok: true }> {
    return this.call("DELETE", `/aratu/obras/${id}`);
  }

  versions(id: number): Promise<{ versoes: Version[] }> {
    return this.call("GET", `/aratu/obras/${id}/versoes`);
  }

  restore(id: number, n: number): Promise<{ ok: true; versao: number; codigo: string; titulo: string }> {
    return this.call("POST", `/aratu/obras/${id}/versoes/${n}/restaurar`, {});
  }
}

/** Bytes as base64url, without padding (PKCE's text). */
function b64url(b: Uint8Array): string {
  let s = "";
  for (const x of b) s += String.fromCharCode(x);
  return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

/** What `startGoogle` left in this tab: the secret and the hash to return to. */
function keptTrip(): { verifier: string; hash: string } | null {
  try {
    const t = JSON.parse(sessionStorage.getItem(PKCE) ?? "null") as { verifier?: string; hash?: string } | null;
    return t?.verifier ? { verifier: t.verifier, hash: t.hash ?? "" } : null;
  } catch {
    return null;
  }
}

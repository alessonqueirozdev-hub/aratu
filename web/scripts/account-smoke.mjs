// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
// The account's Google sign-in and session, against a pretend browser and a
// pretend API: the trip to Google (PKCE), the way back, a first sign-in that
// still owes the terms and the birth date, and the refresh cookie (the
// editor never sends or keeps a refresh token of its own).
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";

const dir = mkdtempSync(join(tmpdir(), "aratu-account-"));
try {
  const out = join(dir, "account.mjs");
  await build({ entryPoints: ["src/account.ts"], outfile: out, bundle: true, format: "esm", platform: "node", logLevel: "silent" });

  const store = () => {
    const m = new Map();
    return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
  };
  globalThis.window = { addEventListener() {} };
  globalThis.localStorage = store();
  globalThis.sessionStorage = store();
  globalThis.location = {
    origin: "https://aratu.live",
    pathname: "/",
    search: "",
    hash: "#/tocar",
    assign(u) {
      this.went = u;
    },
  };
  globalThis.history = {
    replaceState(_s, _t, url) {
      const u = new URL(url, "https://aratu.live");
      globalThis.location.search = u.search;
      globalThis.location.hash = u.hash;
    },
  };

  const calls = [];
  let answers = [];
  globalThis.fetch = async (url, init = {}) => {
    calls.push({ url: String(url), init, body: init.body ? JSON.parse(init.body) : undefined });
    const a = answers.shift();
    return new Response(JSON.stringify(a.body), { status: a.status, headers: { "content-type": "application/json" } });
  };

  const { Account } = await import(pathToFileURL(out).href);
  const account = new Account("/api", () => "pt");

  // The trip to Google.
  await account.startGoogle();
  const go = new URL(globalThis.location.went);
  assert.equal(go.origin + go.pathname, "https://api.musimind.com.br/auth/v1/authorize");
  assert.equal(go.searchParams.get("provider"), "google");
  assert.equal(go.searchParams.get("redirect_to"), "https://aratu.live/");
  assert.equal(go.searchParams.get("code_challenge_method"), "s256");
  const { verifier } = JSON.parse(sessionStorage.getItem("aratu.pkce"));
  assert.equal(go.searchParams.get("code_challenge"), createHash("sha256").update(verifier).digest("base64url"));

  // Nothing to finish while the address has no code.
  assert.equal(await account.finishGoogle(), "none");

  // The way back: a first sign-in is asked for the terms and the birth date.
  globalThis.location.search = "?code=abc";
  globalThis.location.hash = "";
  answers = [{ status: 428, body: { error: "signup_required", access_token: "g-token", email: "ana@example.com", name: "Ana" } }];
  assert.equal(await account.finishGoogle(), "signup");
  assert.deepEqual(calls[0].body, { code: "abc", code_verifier: verifier, exigir_cadastro: true });
  assert.equal(calls[0].url, "/api/auth/social");
  assert.equal(globalThis.location.search, "");
  assert.equal(globalThis.location.hash, "#/tocar");
  assert.equal(sessionStorage.getItem("aratu.pkce"), null);
  assert.equal(account.pending?.email, "ana@example.com");
  assert.equal(account.user, null);

  answers = [{ status: 200, body: { token: "t1", user: { email: "ana@example.com", name: "Ana" } } }];
  await account.completeGoogle({ birthDate: "2013-05-01", guardian: { nome: "Bia", email: "bia@example.com" } });
  assert.deepEqual(calls[1].body, {
    access_token: "g-token",
    exigir_cadastro: true,
    aceiteTermos: true,
    dataNascimento: "2013-05-01",
    responsavel: { nome: "Bia", email: "bia@example.com" },
  });
  assert.equal(account.user?.email, "ana@example.com");
  assert.equal(account.pending, null);
  assert.ok(!localStorage.getItem("aratu.session").includes("refresh"), "no refresh token is kept in the browser");

  // The access token ran out: the cookie (nothing in the body) is traded.
  answers = [
    { status: 401, body: { error: "Invalid token" } },
    { status: 200, body: { token: "t2" } },
    { status: 200, body: { obras: [], proximo_cursor: null } },
  ];
  await account.list();
  assert.equal(calls[3].url, "/api/auth/refresh");
  assert.deepEqual(calls[3].body, {});
  assert.equal(calls[3].init.credentials, "same-origin");
  assert.equal(calls[4].init.headers.Authorization, "Bearer t2");

  // Google refused: the address is cleaned and nothing is signed in.
  await account.signOut();
  await account.startGoogle();
  globalThis.location.search = "?error=access_denied&error_code=x";
  assert.equal(await account.finishGoogle(), "failed");
  assert.equal(globalThis.location.search, "");
  assert.equal(account.user, null);

  console.log("account smoke ok");
} finally {
  rmSync(dir, { recursive: true, force: true });
}

// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Alesson Lucas Oliveira de Queiroz. Terms: LICENSE and NOTICE.md.
// One language per piece: which languages a piece's keywords are written in,
// a gentle word when it mixes them with a way to write it all in one, and the
// same piece shown in another language, to read or to copy. The words come
// from the language's own tables (crates/aratu/src/translate.rs), through
// the compiler.

import type { Aratu, Program } from "./aratu";
import { type Lang, LANGS, tr } from "./i18n";

export interface LanguageOptions {
  aratu: Aratu;
  /** The editor's text now. */
  text: () => string;
  /** Writes the whole piece anew (one undoable change). */
  replace: (text: string) => void;
  /** The language the editor speaks. */
  lang: () => Lang;
}

/** Whether a program's keywords are written in more than one language. */
export function mixed(p: Program): boolean {
  const n = p.languages;
  if (!n) return false;
  return [n.pt, n.es, n.en].filter((x) => x > 0).length > 1;
}

const NAME: Record<Lang, "langPt" | "langEs" | "langEn"> = { pt: "langPt", es: "langEs", en: "langEn" };

export class LanguagePanel {
  private shown: Lang;

  constructor(
    private readonly root: HTMLElement,
    private readonly o: LanguageOptions,
  ) {
    this.shown = "en";
  }

  /** Draws the panel for the program just compiled. */
  render(p: Program | null): void {
    const lang = this.o.lang();
    const root = this.root;
    root.innerHTML = "";

    // A piece that mixes languages: said gently, with a way out.
    if (p && mixed(p)) {
      const n = p.languages!;
      const note = document.createElement("p");
      note.className = "lang-mixed";
      const counts = LANGS.filter((l) => n[l] > 0)
        .map((l) => `${tr(NAME[l], lang)} ${n[l]}`)
        .join(", ");
      note.textContent = `${tr("langMixed", lang)} (${counts})`;
      root.append(note);
      const row = document.createElement("div");
      row.className = "lang-convert";
      for (const l of LANGS) {
        const b = document.createElement("button");
        b.className = "btn";
        b.textContent = `${tr("langConvert", lang)} ${tr(NAME[l], lang).toLowerCase()}`;
        b.onclick = () => this.o.replace(this.o.aratu.translate(this.o.text(), l));
        row.append(b);
      }
      root.append(row);
    }

    // The same piece in another language, to read or to copy.
    const head = document.createElement("div");
    head.className = "lang-view-head";
    const label = document.createElement("span");
    label.textContent = tr("langView", lang);
    head.append(label);
    const seg = document.createElement("span");
    seg.className = "seg";
    seg.setAttribute("role", "group");
    for (const l of LANGS) {
      const b = document.createElement("button");
      b.textContent = l.toUpperCase();
      b.title = tr(NAME[l], lang);
      b.classList.toggle("on", l === this.shown);
      b.onclick = () => {
        this.shown = l;
        this.render(p);
      };
      seg.append(b);
    }
    head.append(seg);
    root.append(head);

    const shown = this.o.aratu.translate(this.o.text(), this.shown);
    const pre = document.createElement("pre");
    pre.className = "lang-view";
    pre.textContent = shown;
    root.append(pre);

    const copy = document.createElement("button");
    copy.className = "btn";
    copy.textContent = tr("langCopy", lang);
    copy.onclick = () => {
      void navigator.clipboard?.writeText(shown).then(
        () => {
          copy.textContent = tr("langCopied", lang);
        },
        () => {},
      );
    };
    root.append(copy);
    const help = document.createElement("p");
    help.className = "note";
    help.textContent = tr("langHelp", lang);
    root.append(help);
  }
}

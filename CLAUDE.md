# MoonDeep — Claude Code notes

`AGENTS.md` in this repository root is the primary instruction file. Read it first; it covers MoonDeep's systems (Battle-Lust, Depth, the five conditioning tracks, the Untouched Path), the honest status of this checkout, the core/app architecture, and the documents of record. This file adds only Claude-Code-specific notes.

## Claude-specific notes

- Load `skills/moondeep/SKILL.md` before implementing a slice, tuning a design number, adding a track, or editing design documents — it carries the gate discipline (G0–G6, slice test floors) and the document-ownership map in operational form.
- This checkout has no source manifest: do not run cargo commands expecting a buildable tree, and do not report build or playability results from it. If a task needs the build tree, say so rather than inventing one.
- Name discipline matters here: the heroine is **Solenne** and the alter ego is **Umbra**. The roadmap and some founding documents still say Odette/Odile — treat those as pre-rename history (the ruling is in `docs/design-contracts.md`), and use the current names in anything new.
- Check `.ai/memory/current.md` for current state before acting on the roadmap; it was refreshed 2026-11-27 to current canon and is the fastest accurate picture of where the build stands.
- Report progress in the repo's own language: "the build at gate Gn", never "the game", until G6 passes.

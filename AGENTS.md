# MoonDeep — agent instructions

MoonDeep is Nice Thoughts Ranch's painterly fantasy adventure RPG: the story of **Solenne**, a proud knight, and **Umbra**, the cursed alter ego who shares her body. (Renamed Odette → Solenne and Odile → Umbra by Owner ruling, 2026-11-26; see `docs/design-contracts.md`. Older documents still using the old names are historical — do not propagate the old names into new work.)

Its heart is a pair of coupled systems:

- **Battle-Lust** — the expedition clock: a per-character bar (0–100) raised only by enemy lust-channel attacks, which never decays in the field. Accumulated lust, not hit points, forces the retreat to town, and in its upper band her commands can be replaced by her own desires.
- **Depth** — the campaign-long ratchet beneath it: deliberate hypnotic conditioning at shrines, moonwells, and a town mesmerist's music box, where every tier trades a little more of her — susceptibility, a named trigger, Umbra's growing presence — for powers no shallow girl has.

Around those axes sit the five **conditioning tracks** (Dairy, Slave, Brainwashed, Bondage, Breeding), each a craving with its own economy, presentation, and pair of endings, and the **Untouched Path**: a vow that pays nothing for a whole campaign and everything at the end.

## Status — read this before claiming anything

- Design is complete and approved; the build was commissioned 2026-10-26.
- Version of record: **0.1.0**, development register (see `VERSION`).
- This checkout (the Slint design branch) carries design documents and packaging artefacts only — no source manifest. Make no playability claim from this tree.
- The build is honestly reported as "the build at gate Gn" until it passes the studio play gate (G6). Nothing is called "the game" in public-facing text before G6.

## Architecture (of record in `docs/roadmap.md`)

- Engine: Rust + Bevy — latest Rust, one pinned Bevy version per project.
- `moondeep-core` — pure Rust, zero engine references: every rule deterministic and headless-testable. **Core decides.**
- `moondeep-app` — the thin Bevy shell: it draws and plays sound; it never decides a game outcome.
- The build runs slices S0–S9 under gates G0–G6, core-first and gate-kept. S0 (workspace + tuning skeleton) is the next step in the founding plan.
- Two binding commission conditions: (1) MoonDeep is a learning vehicle — it deliberately uses Bevy tooling the studio has not used yet, but novelty must ride on genuine use, each new tool assigned to the slice where it is actually the right tool; (2) MoonDeep's build is simultaneously designed as a level track for Hands-On — the curriculum edit itself is gated separately and this repo does not touch the Hands-On tree.
- Art is the bottleneck and is not scheduled anywhere; do not pretend otherwise in plans or reports.

## Documents of record

- `docs/roadmap.md` — the build plan: architecture, slices S0–S9, gates G0–G6, open forks.
- `docs/design-conditioning-tracks.md` — the conditioning tracks, sessions, the benefit engine, craving, the three launch tracks, the Untouched Path.
- `docs/design-hypnosis.md` — the Depth system: the bargain tier by tier, and its fusion with Battle-Lust.
- `docs/design-contracts.md` — naming and contract rulings (including the Solenne/Umbra rename).
- `docs/design-setting.md`, `docs/art-bible-hoteltales-grammar.md`, `docs/slint-android-architecture.md`, `docs/PHORGE-PLAN.md`, `docs/ardor-commission.md` — setting, art direction, and platform/commission plans.
- `.ai/memory/` — the repo's working memory: current state, decisions, handoffs (bloch layout).

## Skill in this repo

- `skills/moondeep/SKILL.md` — project conventions: the core-first architecture, gate discipline G0–G6 with slice test floors, which design document owns what, determinism and twin-run evidence, the texture ladder, the audio silence rule and torori contracts, and studio attribution. Use it when implementing a slice, tuning a design number, adding a track, or editing any file in this repository.

## Working rules

- When a design number or rule is in question, the design document that owns it wins over code, memory, or inference — find the owning document first.
- Determinism is evidenced, not asserted: slices carry twin-run evidence and meet their gate's test floor before the gate is reported passed.
- Audio follows the studio silence rule: nothing audible is produced or played by agents; sound work is specified and delivered as files.
- Studio attribution is NTRanch; there is no Light Show linkage for this title.

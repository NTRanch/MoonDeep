# MoonDeep

![MoonDeep — pendulum and swan feathers](assets/moondeep-header.png)

A painterly fantasy adventure RPG from Nice Thoughts Ranch.

MoonDeep is the story of **Solenne**, a proud knight, and **Umbra**,
the cursed alter ego who shares her body, negotiating one life
between them. (Renamed Odette → Solenne and Odile → Umbra by Owner
ruling, 2026-11-26; see `docs/design-contracts.md`.) Its heart is a pair
of coupled systems. **Battle-Lust** is the expedition clock: a
per-character bar (0–100) raised only by enemy lust-channel
attacks, which never decays in the field — accumulated lust, not
hit points, is what forces the retreat to town, and in its upper
band her commands can be replaced by her own desires. **Depth**
is the campaign-long ratchet beneath it: deliberate hypnotic
conditioning at shrines, moonwells, and a town mesmerist's music
box, where every tier trades a little more of her — susceptibility,
a named trigger, Umbra's growing presence — for powers no shallow
girl has. Around those two axes sit the **conditioning tracks**
(Dairy, Slave, Brainwashed, Bondage, Breeding), each a craving with its own economy,
presentation, and pair of endings — hers to choose, a partner's to
teach, or an enemy's to imprint — and, for the hardest road, the
**Untouched Path**: a vow that pays nothing for a whole campaign
and everything at the end.

## Status

Design complete and approved; build commissioned 2026-10-26.
Version of record: **0.1.0**, development register, first stamped
2026-12-02 (see `VERSION`). The roadmap's slices are core-first and
gate-kept, and the build is honestly reported as "the build at
gate Gn" until it passes the studio play gate (G6). This checkout
(the Slint design branch) carries design documents and packaging
artefacts only — no source manifest — so no playability claim is
made from this tree.

## Documents of record

- [docs/roadmap.md](docs/roadmap.md) — the build plan: the
  `moondeep-core` / `moondeep-app` architecture, slices S0–S9,
  gates G0–G6, and the open forks.
- [docs/design-conditioning-tracks.md](docs/design-conditioning-tracks.md)
  — the conditioning tracks, sessions and the benefit engine,
  craving, the three launch tracks, and the Untouched Path.
- [docs/design-hypnosis.md](docs/design-hypnosis.md) — the Depth
  system: the bargain, tier by tier, and its fusion with
  Battle-Lust.
- `.ai/memory/` — the repo's working memory: current state,
  decisions, handoffs (bloch layout).
- `skills/moondeep/` — the project skill for working in this
  repository.

## Tech

One pure-Rust core, two shells. The core (`moondeep-core`) holds
every rule — Battle-Lust, Depth, tracks, craving, the vow —
deterministic, headless-testable, and free of engine references;
the shells only render core state and forward input. The Bevy
shell (`moondeep-app`) is the desktop face; the Slint shell
(`moondeep-slint`, Slint 1.19.1) is the Android-first face, added
2026-11-26 — see `docs/slint-android-architecture.md`, which
preserves the Bevy shell rather than replacing it. If a shell were
swapped tomorrow, only that shell would change.

MoonDeep's build doubles as a lesson track for the studio's
teaching game, Hands-On: the **Moonlight Track** (M1–M8, designed
in the roadmap §6) twins each MoonDeep slice with a level whose
host pair is Solenne and Umbra themselves.

## License

BSD 2-Clause — see [LICENSE](LICENSE). Copyright (c) 2026,
Nice Thoughts Ranch.

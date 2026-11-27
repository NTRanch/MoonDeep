# The Slint Shell — Android Architecture and Interactive Animation

**Status:** Owner commission, 2026-11-26: MoonDeep is also an
Android game, built with Slint, with interactive animation. This doc
adds a second shell to the architecture the roadmap established. It
does not amend the roadmap's core laws, its Bevy tooling map (§3),
or its slice gates for the Bevy shell; where this doc's slices (A1–
A4) meet the roadmap's slices (S0–S9), the core work is shared and
counted once.

**Amendment 2026-11-26 22:25 PT — Decision 6 ruled
CONDITIONALLY: the Slint version pin.** The estate pin is Slint
**1.19.1 if** the Torogao Mobile feasibility test passes (the
completion lane's gates plus an APK/AVD smoke, run against
Torogao Mobile bumped from its proven 1.14.1 lockfile; evidence
lane running, record at the hatch-side
`~/workspace/slint-119-feasibility-20261126/RECORD.md`), **else
1.14.1**, Torogao's proven lockfile. ~~The pin is *not* settled:
a follow-up entry records the final version when the verdict
lands. §5.1 is recorded resolved-conditionally.~~ (Struck
2026-11-26 23:30 PT — the verdict landed; see the Decision 6
final-resolution amendment below and §5.1.)

**Amendment 2026-11-26 22:26 PT — Decision 7 ruled: tilt
input.** Drag/pointer parallax is the baseline; device tilt is
an opportunistic enhancement only, never required for any
beat. §5.3 is recorded resolved; §2.3's parallax bullet already
states this and now stands as ruled, not proposed.

**Amendment 2026-11-26 22:27 PT — Decision 8 ruled: desktop
Slint scope.** MoonDeep's desktop Slint build is a dev/tuning
surface only; promoting it to a shipped desktop face is a
separate future decision. §5.5 is recorded resolved.

**Amendment 2026-11-26 22:27 PT — Decision 9 ruled:
package/version continuity.** The Slint shell *continues* the
Bevy demo's version line under `ai.ntranch.moondeep`; there is
no version restart. §5.4 is recorded resolved, ahead of the
release-time ruling it originally waited for.

**Amendment 2026-11-26 22:39 PT — heroine rename.** The
heroine's outer identity is renamed **Odette → Solenne** and
her inner identity **Odile → Umbra** (Owner ruling; the full
amendment and mapping are recorded at the head of
docs/design-contracts.md). This doc's governing text — the
scene grade's two registers — now reads Solenne and Umbra.

**Amendment 2026-11-26 23:30 PT — Decision 6 FINAL
RESOLUTION: the Slint pin is 1.19.1.** The feasibility test
the 22:25 PT conditional ruling waited on has landed:
verdict **FEASIBLE-WITH-CHANGES** (record at the hatch-side
`~/workspace/slint-119-feasibility-20261126/RECORD.md`), and
the change set is landed on Torogao Mobile (branch
`pax/torogao-mobile-20261126`, commit a460c7b) with the
completion lane's gates at baseline parity. The four
changes: (1) torogao-mobile-slint's slint/slint-build
pinned =1.19.1, no code changes; (2) torogao-tui ratatui
=0.29.0 → =0.30.2; (3) a vendored fontique 0.12.0 patch
(fontconfig-dlopen added to its system feature); (4) a
vendored bindgen 0.73.2 patch (its syn requirement narrowed
to "2") — both patches drop-when-fixed upstream. Cost: the
APK grows +12.3% (52,511,283 B against the 46,772,787 B
1.14.1 build), from skia-safe 0.89 → 0.157. The conditional
wording above and in §5.1 is struck in place; §5.1 records
the final resolution.

---

## 1. Architecture — one core, two shells

The roadmap's §1 split stands unchanged:

```
moondeep/                       (workspace)
├── crates/
│   ├── moondeep-core/          pure Rust game logic — ZERO engine refs
│   ├── moondeep-app/           the Bevy shell (desktop; roadmap §3's learning map)
│   └── moondeep-slint/         the Slint shell (Android-first; this doc)
└── assets/                     shell-side only
```

- **`moondeep-core` stays authoritative and engine-free.** Every
  rule the design docs specify — battle, conditioning, contracts
  (docs/design-contracts.md), craving, depth, economy, expedition,
  party, rng, session, tracks, vow, world — lives in core,
  deterministic and headless-testable, exactly per roadmap §1.1.
  The contracts module joins that table; nothing about the Slint
  shell changes a single core number.
- **`moondeep-slint` renders core state and forwards input —
  nothing else.** The roadmap §1.2 shell rule carries over verbatim:
  **the shell never decides a game outcome.** If a number changed,
  core changed it. The shell's data flow is one-directional:
  core snapshot → view-model → Slint properties; player input →
  core commands → new snapshot. Dialogue ordering, clause
  evaluation, craving clocks, the disobedience roll — core decides,
  the shell renders the decision.
- **The Bevy shell is preserved, not deleted.** It remains the
  desktop game face and the studio's Bevy learning vehicle
  (roadmap §3 stands). The Slint shell is the Android face. The two
  shells share core and assets; neither shell's presentation code
  leaks into the other.
- **Android-first, desktop as the dev surface.** The Slint crate
  builds for Android as its shipping target and for desktop
  (Slint's desktop backend, same crate, same UI definitions) as
  the tuning/dev surface — the screen the studio iterates on
  before an APK is cut. This is a deliberate deviation from the
  Torogao Mobile precedent, which pairs its Slint Android shell
  with a separate GPUI desktop shell: MoonDeep's desktop *game*
  face already exists (Bevy), so a third UI codebase would buy
  nothing. The Slint desktop build is a developer surface, not a
  third product.

**Packaging precedent (verified on primo, 2026-11-26).** The
estate's proven Slint Android pipeline is Torogao Mobile's:
worktree `~/.local/share/pax/torogao-mobile-20261126/wt` on primo,
crate `crates/torogao-mobile-slint/` (Slint UI in `ui/`, `build.rs`
compiling the `.slint` sources) over the shared engine-free
`crates/torogao-mobile-core/`, packaged by
`crates/torogao-mobile-slint/packaging/build-apk.sh` — the
hand-rolled pipeline: `cargo ndk -t arm64-v8a -t x86_64 build
--release --lib` (NDK 30.0.16248370 at `/opt/android-sdk`), then
`aapt2 link` against `packaging/AndroidManifest.xml`, zipalign,
apksigner. `moondeep-slint` copies this pipeline's *shape* —
per-crate `packaging/` with `build-apk.sh` + `AndroidManifest.xml`
— with MoonDeep's own package identity: the 2026-10-27 demo shipped
as `ai.ntranch.moondeep` 0.1.0 (the Bevy demo APK), and the Slint
shell succeeds it as the Android build of record under the same
package id; version continuity at release time is Open Decision 4.
(Decision 4 was ruled early — 2026-11-26 22:27 PT, Decision 9 of
the walk: the version line continues; see §5.4.)

## 2. The interactive animation model

Slint is a property-and-binding UI runtime, not a sprite engine;
the model below is built from what it does well — declarative
property animation, layered image composition, timers, and touch
areas — and keeps every animation a **function of core state plus
a presentation clock**. The presentation clock interpolates; it
never feeds core. Shipped animation is code (D-1397): a scene's
motion is a frozen, hashed scene spec — layer stack, strips, and
animation curves compiled at build time — never a video file.

### 2.1 Layer composition

Every animated scene is a stack of independently transformable
layers (authored per the art bible §4.2):

```
foreground vignette / glow FX
expression overlay set · state-wash overlay (blush, eyeshadow)
hair front · costume layer · body base · hair back
mid props (animated background characters, pendulums, motes)
background plate (near / mid / far depth layers)
```

Each layer carries Slint-animated properties (x/y offset, scale,
rotation, opacity). Characters are never flattened paintings
(art bible §4.2): the layer stack is what makes the beats below
possible.

### 2.2 The standing beats (always on)

- **Breathing.** A slow scale/translate loop on the body-base +
  costume group; rate and depth are state inputs — calm in town,
  quickened in the Lust upper bands, slowed and deepened in
  subspace. Core state sets the parameters; the loop is shell-side.
- **Blink.** The expression overlay swaps to the closed-eye frame
  on a presentation-clock timer with seeded variation (the
  variation draws from a shell-local stream — presentation
  randomness never touches the run's seeded RNG).
- **Hair and cloth sway.** Per-layer offset loops with phase
  offsets down the stack (hair back lags body, hair front lags
  hair back), amplitude scaled by scene wind/motion state.
- **The living background.** Mid-layer props animate on their own
  loops: shrine pendulums, moonwell glow drift, town background
  characters on short strip cycles (art bible §1.8: animated
  scenes are the norm).

### 2.3 Interaction beats (the "interactive" in the commission)

- **Tap — reaction beat.** A tap on a character fires a short
  authored beat: expression overlay change, a small squash-and-
  settle on the character group, and the character's reaction
  line if core has one queued for the context. The tap is input
  to core (it may advance dialogue or table a clause); the beat
  is the shell's rendering of the response.
- **Hold — trance deepening.** A sustained hold (≥ the tuning
  threshold) renders trance arriving: the scene grade (§2.4)
  drifts toward the Umbra register, breathing slows, motes gather
  from Depth 3. Releasing early settles back. Whether a session
  *actually* begins is core's decision on the completed input;
  the hold is the player *asking*, rendered honestly.
- **Drag — look-target follow.** Dragging moves a look-target;
  eye and head layers offset toward it within authored limits,
  hair lagging. On release the gaze returns by the same curves.
- **Parallax.** Background depth layers offset against the
  character plane — by drag on touch devices, by pointer position
  on desktop. Device tilt is opportunistic only (Open Decision 3):
  drag is the baseline every build supports. (Ruled
  2026-11-26 22:26 PT, Decision 7: tilt stays opportunistic,
  never required; see §5.3.)

### 2.4 The scene grade — duality as a render parameter

Every scene carries a grade parameter `g ∈ [0, 1]`: 0 is the
Solenne register (warm/cream/gold), 1 is the Umbra register
(black/teal-glow) per the art bible §2. Core state computes the
*target* — from Depth tier, the live Umbra-clause share of the
ledger, subspace, the Succumb band, time of day — and the shell
interpolates `g` smoothly toward it (no frame cuts; the studio's
standing rule that parameter travel is smooth). The player learns
to *see* the negotiation: a room that cools and teals as Umbra's
terms accumulate is the contracts system rendered as light.

### 2.5 Authored beats and strips

Set-piece motion (a clause signing, a Depth tier's arrival, a
Succumb) plays as **sprite-strip playback**: frame strips authored
per beat, played by the shell at the spec's rate, composited in
the layer stack. A beat ships as a frozen scene spec — strip ids,
layer curves, grade curve, cue points for torori audio — hashed
with the clause/scene data it serves (the D-1397 form factor,
shared with the contracts clause sets). Twin-render determinism
applies to specs: the same spec + same core state renders the
same beat, modulo the estate's measured GPU noise floor.

### 2.6 Budgets (tuning constants, first-pass)

- Target 60 fps on a mid-range Android device; degrade steps in
  order: drop parallax → halve sway layers → standing beats only.
  Degrading is a tuning decision recorded per device class, never
  a silent frame-drop.
- Layer count per scene ≤ 24; strip frames per beat ≤ 96 at
  shipping resolution; masters live at the texture ladder's top
  (art bible §4.1) and ship at the ladder step the eye sets.

## 3. Screen inventory — v1 of the shell

| Screen | Renders (core modules) | Notes |
|---|---|---|
| Consent / age gate | — (shell-only) | Precedes any core session; no game state exists behind it. Never bypassable by any in-game flow (the Torogao Mobile Step 2B rule, adopted here): helper-like shortcuts, deep links, and restored saves all land on the gate first |
| Town dollhouse map | `world` (day clock), `party` (positions) | The art bible §3 cross-section: stacked cutaway locations, chibi-head/figure markers, medallion HUD with day phase and the Temptation tremble while sworn |
| Dialogue (two registers) | dialogue data; `tracks`, `contracts` (DIALOGUE_ORDER) | Parchment register for standing scenes, minimal bar for close-ups (art bible §3); the shell renders the option order core decided |
| Contract ledger + negotiation | `contracts` | Parchment document surface: live clauses under current § citations, proposal/counter-proposal flow with values and envelopes shown, the capped ledger log; striking and graduation are first-class actions |
| Body & Tracks wheel | `tracks`, `conditioning`, `craving`, `depth`, `vow`, `contracts` (ledger summary) | The tracks doc §6 wheel — portrait, track dials with tier pips, craving clocks, Depth pips, the Temptation needle while sworn — plus the ledger's one-line summary (live clause count by chapter) as the corruption readout |
| Subspace session | `session`, `depth` | Interval flow with the extend-at-the-door choice and its craving cost shown (tracks doc §3); hold-to-deepen interaction (§2.3); torori cues per the audio contract — silent-verification only (standing audio rule) |
| Battle stance screen | `battle`, `expedition`, `rng` (presentation only) | Lust bar, band rendering, disobedience outcomes rendered as core reports them (clause-sourced entries cited by §); Trance and Yield stances as first-class verbs |

## 4. Build order (shell slices)

Each slice gated in the studio's style: build + strict clippy +
fmt, AVD install-and-launch proof for anything claiming Android,
screenshots at judging size for anything claiming presentation.

- **A1 — Skeleton + packaging proof.** `moondeep-slint` crate:
  consent gate + one animated scene (layer stack, breathing,
  blink, grade slider driven by a debug control) packaged through
  the copied Torogao pipeline; APK installs and launches on the
  AVD; desktop build runs the same UI. *Proves the pipeline
  before any content rides on it.*
- **A2 — Dollhouse + dialogue.** Town cross-section with markers
  and medallion clock on live `world` state; both dialogue
  registers on core dialogue data. (Rides on roadmap S1/S4 core
  data work.)
- **A3 — Ledger + wheel.** Contract ledger and negotiation screens
  on the `contracts` module; Body & Tracks wheel complete.
  (Rides on the contracts core story and roadmap S6.)
- **A4 — Session + battle surfaces.** Subspace session screen with
  hold-to-deepen; battle stance screen. (Rides on roadmap
  S2/S6.) After A4 the shell renders every v1 screen; hardening
  and the play gate are the roadmap's S9, shared.

## 5. Open decisions

1. **Slint version pin.** One version per project, upgrades are
   deliberate events (the roadmap Fork B discipline, applied to
   Slint). The exact pin is set at A1's brief from what the
   Torogao Mobile build already proves on primo. Decider: Owner.
   **RESOLVED — CONDITIONAL, 2026-11-26 22:25 PT (Decision 6).**
   ~~The pin is Slint **1.19.1 if** the Torogao Mobile
   feasibility test passes — the completion lane's gates
   (core and facade tests, strict clippy, fmt) plus an APK
   build and AVD smoke, run on Torogao Mobile bumped from
   its proven 1.14.1 lockfile; evidence lane running, record
   at the hatch-side
   `~/workspace/slint-119-feasibility-20261126/RECORD.md` —
   **else 1.14.1**, the proven lockfile. No final version is
   settled by this entry: a follow-up resolution records the
   pin when the feasibility verdict lands, and A1's brief
   takes its pin from that entry.~~
   **RESOLVED — FINAL, 2026-11-26 23:30 PT (Decision 6,
   final resolution).** The feasibility verdict is
   **FEASIBLE-WITH-CHANGES** and the pin is Slint
   **1.19.1**. The four changes, landed on Torogao Mobile
   (branch `pax/torogao-mobile-20261126`, commit a460c7b)
   with the completion lane's gates at baseline parity
   (core 59/59, facade 13/13, workspace tests 440 passed /
   1 failed — the pre-existing torogao-format jsonfmt
   failure only — clippy and fmt clean, APK build and AVD
   smoke pass): (1) torogao-mobile-slint slint/slint-build
   pinned =1.19.1, no code changes; (2) torogao-tui ratatui
   =0.29.0 → =0.30.2; (3) vendored fontique 0.12.0 patch —
   fontconfig-dlopen added to its system feature; (4)
   vendored bindgen 0.73.2 patch — syn requirement narrowed
   to "2". Both vendored patches are drop-when-fixed
   upstream. Cost: APK +12.3% — 52,511,283 B against
   46,772,787 B at 1.14.1 — from skia-safe 0.89 → 0.157.
   Evidence: the hatch-side
   `~/workspace/slint-119-feasibility-20261126/RECORD.md`.
   A1's brief takes its pin from this entry: **1.19.1**.
2. **Strip format.** PNG sequences at authoring, packed to a
   texture atlas at build time (recommended — draw-call and
   memory discipline on Android), vs sequences shipped as-is.
   Decider: technical lead at A1, on measured APK size.
3. **Tilt input.** Drag/pointer parallax is the baseline; device
   tilt is opportunistic where sensors and permissions allow,
   never required for a beat. Decider: Owner at A2.
   **RESOLVED 2026-11-26 22:26 PT (Decision 7), as written
   above:** drag/pointer parallax is the baseline every build
   supports; device tilt is an opportunistic enhancement only,
   never required for any beat.
4. **Package/version continuity.** The Slint shell succeeds the
   Bevy demo APK under `ai.ntranch.moondeep`; whether its first
   release continues the demo's version line or restarts it is a
   release-time ruling. Decider: Owner, at first release.
   **RESOLVED 2026-11-26 22:27 PT (Decision 9), ahead of first
   release:** the Slint shell *continues* the Bevy demo's
   version line under `ai.ntranch.moondeep`; there is no version
   restart. The first Slint release takes the next version on
   the demo's line.
5. **Desktop Slint scope.** The desktop build is a dev/tuning
   surface only; promoting it to a shipped desktop face would be
   a new decision, not an A-slice side effect. Decider: Owner.
   **RESOLVED 2026-11-26 22:27 PT (Decision 8), as written
   above:** the desktop Slint build is a dev/tuning surface
   only; promoting it to a shipped desktop face is a separate
   future decision, not an A-slice side effect.

---

## Amendment — 2026-11-26 (Torogao runtime adoption planned)

**Superseded-pending-plan:** §1's shell section (the
`moondeep-app` Bevy shell as the desktop game face, and this
doc's framing of `moondeep-slint` as a shell over core alone)
is superseded pending the adoption plan at
`~/workspace/moondeep-torogao-adoption-20261126/PLAN.md`
(hatch-side plan record, 2026-11-26).

Per the Owner's rulings of 2026-11-26 21:29 PT (full Torogao
runtime adoption for MoonDeep) and 21:30 PT (the Torogao
Android path is built as part of the adoption, MoonDeep its
vehicle and first consumer):

- MoonDeep is hosted, presented, saved, and shipped by
  Torogao's layers (D-457); the simulation remains
  `moondeep-core`, engine-free and authoritative — the §1 core
  laws are unchanged and are the plan's foundation.
- Slint remains the presentation layer — now as the surface of
  a new torogao-tree host crate, `torogao-android`, which
  generalizes the Torogao Mobile packaging proof into the
  engine's own Android path (plan §4). This doc's §§2–4
  (animation model, screen inventory, build order) stand as
  the presentation spec the host implements; its A-slices are
  re-expressed as the plan's rungs T1–T4.
- The Bevy shell is not built; the roadmap's Bevy learning-
  vehicle condition is retired for MoonDeep by the same ruling.
  The Moonlight Track is recorded RE-HOST PENDING (plan §3.2).

This amendment records the rulings; where this doc and the
plan differ, the plan governs until the plan's rungs land and
this doc is revised in full.

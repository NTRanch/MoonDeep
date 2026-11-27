# moondeep-slint — MoonDeep for mobile

MoonDeep's Android build of record: the moonwell negotiation as a
Slint shell over a pure-Rust state machine, ported to the current
design canon (design branch `pax/moondeep-slint-design-20261126`,
§§12–16). Version 0.2.0 — the version line continues the Bevy
demo's (Decision 9: no restart).

- **Scene:** the moonwell chamber. Solenne stands in the admitted
  bust anchor (breathing, sway, parallax); Umbra's adopted frame
  gathers behind her as her share of the Ledger grows. Tap the
  figure for a reaction; press-and-hold to deepen the trance —
  the grade goes teal, Umbra surfaces, the pendulum wakes.
- **Contracts (§12/§5):** three proposers (Umbra, Solenne, the
  World) lay clauses on the table; a clause's value is computed
  (triggerWeight × Π restrictionFactors × Σ obligationWeights),
  never authored. SIGN enters a clause into the Ledger at face
  inside the negotiation envelope; above it, the difference is
  paid in the open. § numbers are positional and renumber on a
  strike; striking costs 2× current value. The ledger log keeps
  the last 100 entries — the contract, inspectable.
- **The merged economy (§13):** Lust is the one wanting-side
  currency. Corruption is a ledger of marks in five tracks —
  Dairy, Slave, Brainwashed, Bondage, Breeding — never a scalar.
  Faith is the vow currency and her power battery: while the
  Untouched vow holds, prices denominate in Faith, self-play
  suspends, and suffered entries feed Temptation at double
  rate; the vow check runs at the rest after Temptation fills.
- **Embodiment (§15):** every track pairs a boon with its cost
  at the threshold. Need is visible, rises with embodiment,
  vents only by the track's act (or slow rest decay), and at
  cap fires its fixation deterministically at her next turn —
  fixation never consents. Investment buys depth with Lust;
  purification burns marks with Faith and never vents need.
  Umbra drafts her clauses against the most neglected track
  (§16).
- **Architecture:** `src/logic.rs` is the pure-Rust state
  machine (unit-tested, half adversarial); `src/audio.rs` is
  the cue contract — core events drain to a sink at the
  player's levels, silent by design until a real backend is
  bound and samples land; `src/lib.rs` is the thin Slint shell
  that renders the state and runs the 50 ms animation clock.
  No video anywhere; all motion is code (D-1397).

Build:

```sh
cargo test                 # state-machine gates
cargo run                  # desktop development surface
packaging/build-apk.sh     # signed fat APK (arm64 + x86_64)
```

Package id: `ai.ntranch.moondeep` — the game's own identity,
continuing the demo's line.

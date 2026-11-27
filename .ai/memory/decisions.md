# Decisions (studio rulings)

- COMMISSION (2026-10-26): MoonDeep is a commissioned build, not
  a study. The design documents in `docs/` are approved as
  drafted; changes to them are design decisions, recorded here.
- ENGINE (2026-10-26): Rust + Bevy. The game is turn-based,
  state-heavy, and content-heavy; the choice is a studio-stack
  decision — the deterministic rig runtime, the reaction-audio
  contracts, and the seeded-RNG fixed-step idiom the design
  leans on are all Rust, and the build shares a spine with the
  studio's other Bevy work. Latest Rust; the Bevy version is
  pinned per project and upgrades are deliberate events
  (roadmap §7, Fork B).
- NAMES (2026-10-26): the title is **MoonDeep**. The heroine is
  **Odette** (a proud knight, the white swan); her alter ego is
  **Odile** (single-l, the ballet spelling; an initial double-l
  spelling was corrected the same day). Runner-up pair Celeste /
  Noctis was considered and not adopted.
- LEARNING VEHICLE (2026-10-26): the build deliberately uses
  Bevy tooling the studio has not used before (roadmap §3),
  assigned where each tool is genuinely the right one — novelty
  rides on real use, never on novelty for its own sake.
- HANDS-ON TRACK (2026-10-26): MoonDeep's build is designed as
  the Moonlight Track (M1–M8) for Hands-On, hosted by Odette
  with Odile as second voice. The track design lives in roadmap
  §6; the Hands-On curriculum edit is gated separately.
- HEADER (2026-10-26): the keeper header is
  `assets/moondeep-header.png` — the pendulum-and-swan-feathers
  treatment, borderless form.
- TEXTURE LADDER (standing studio rule): build and test at the
  highest quality first (lossless masters, full resolution,
  memory accepted), then step down incrementally, measuring at
  each step; the shipping floor is set by eye, one tier above
  the step that stops cutting it.
- AUDIO (standing studio rule): no audio testing is ever
  audible unless the studio expressly presses play. Generation,
  QC, and verification are silent — loudness, waveform, and file
  metrics only; nothing autoplays. Reaction audio follows the
  torori contracts; the conditioning trigger snap is the
  identical sample every time.
- ATTRIBUTION: public artifacts carry studio attribution only
  (Nice Thoughts Ranch).
- SLINT ANDROID SHELL (2026-11-26): Owner direction —
  MoonDeep is also an Android game, built with Slint. A new
  `moondeep-slint` shell renders `moondeep-core` state,
  Android-first, with desktop as the dev surface;
  interactive animation (layered sprites, touch-reactive
  beats, a state-driven scene grade) is part of the
  commission. The Bevy shell is preserved as the desktop
  face; the core is unchanged and remains authoritative —
  the shell never decides an outcome. Design:
  docs/slint-android-architecture.md.
- CONTRACTS (2026-11-26): Owner direction — contracts are
  adopted as the corruption mechanic: a clause ledger that
  mediates Odette and Odile. Corruption is expressed as the
  ledger — itemized clauses under positional § citations —
  never as a scalar meter. The grammar shape is adapted
  from the studio's clause census under Tier A (shape only;
  all clause content estate-original), framed by the D-1180
  inversion: clauses accrue because she wants more,
  renegotiation is outgrowing, and consent architecture is
  never priced and never a clause. Design:
  docs/design-contracts.md.
- ART DIRECTION (2026-11-26): Owner direction — the whole
  game's art style is reverse-engineered at the grammar
  level from Hotel Tales (TopHouse): painterly airbrushed
  anime, ornate costume detail, depth-of-field VN framing,
  a warm base palette with teal-cyan glow, a dollhouse
  location view, two dialogue registers, animated scenes
  as the norm. Grammar only — no character, composition,
  costume, or text transfers. In MoonDeep the palette
  splits into the duality registers: Odette warm / cream /
  gold, Odile black / teal-glow. Bible:
  docs/art-bible-hoteltales-grammar.md.
- TOROGAO RUNTIME ADOPTION (2026-11-26): Owner ruling —
  MoonDeep adopts Torogao (D-457) as its runtime: hosted,
  presented, saved, and shipped by Torogao's layers. The
  simulation remains moondeep-core, engine-free and
  authoritative; the Bevy shell is not built and MoonDeep's
  Bevy learning-vehicle condition is retired. The Moonlight
  Track is RE-HOST PENDING on the new surface (Hands-On
  maintainers' gated edit). Ardor is commissioned in
  parallel as the authoring seam. Plan:
  ~/workspace/moondeep-torogao-adoption-20261126/PLAN.md.
- TOROGAO ANDROID PATH (2026-11-26): Owner ruling — the
  Torogao Android path is built as part of the MoonDeep
  adoption, with MoonDeep as its vehicle and first consumer:
  a torogao-android host crate in Torogao's own tree,
  presentation via Slint, packaging generalized from the
  Torogao Mobile proof (cargo-ndk + aapt2, NativeActivity,
  embedded-dex discipline). First buildable slice and gates:
  the adoption plan §4.7 / Rung T1.
- ADOPTION PLAN DECISIONS — ALL SIX AS RECOMMENDED
  (2026-11-26): Owner approval of the MoonDeep × Torogao
  adoption plan (~/workspace/moondeep-torogao-adoption-
  20261126/PLAN.md), in the Owner's words: "go with your
  rec". The six plan decisions stand adopted as recommended:
  (1) MoonDeep's simulation stays its own core, HOSTED BY
  Torogao — no AUTH-G re-expression of the simulation;
  (2) the Moonlight Track is re-hosted on the new surface,
  not retired; (3) torogao-android lives in TOROGAO's tree;
  (4) the Android device floor is set at Rung T4, from
  measurements; (5) the audio rung T5 is sequenced before
  the T6 play gate — pre-T5 builds are labelled silent;
  (6) package/version continuity is a release-time concern.
  First buildable slice: T1-S, the torogao-android spike in
  the Torogao tree (branch pax/torogao-android-spike-20261126).
- CONTRACTS ECONOMY — MERGED MODEL (2026-11-26 22:21 PT):
  Owner ruling on design-contracts.md §12.1, in the Owner's
  words: "Adopt the merged model". Resolves §12.1. The
  Desire/Resolve economy is superseded: Lust is the single
  spendable wanting-side currency (the Desire wallet is
  retired); Faith absorbs Resolve and doubles as the battery
  behind Odette's warrior-monk power; Corruption is a ledger
  of marks in per-domain tracks with paired boon/cost
  embodiment thresholds; purification is Faith spent to burn
  marks, bought with strength. Full spec:
  docs/design-contracts.md §13 (Amendment 2026-11-26 22:21 PT).
- PARTY SCOPE — CLAUSES FROM THE START (2026-11-26 22:22 PT):
  Owner ruling on design-contracts.md §12.2. Resolves §12.2.
  The Odette-only v1 scope is overruled: party members carry
  clauses from game start, driven by generic (template) desire
  lines rather than per-heroine authored hidden-desire lines.
  Per-heroine authored lines remain a later deepening, not a
  v1 gate. Recorded at docs/design-contracts.md §12.2; §3's
  subject field amended.
- IMPRINT CLAUSE TIMING — TOWN HARVEST (2026-11-26 22:22 PT):
  Owner ruling on design-contracts.md §12.3. Resolves §12.3.
  Imprint clauses are offered at the town harvest moment, not
  at fight end — adopting the doc's recommendation as written.
  §5's World-proposer harvest flow stands unchanged.
- DECISION 2 REVERSED — ODETTE ONLY IN V1 (2026-11-26 22:23 PT):
  Owner reversal of the PARTY SCOPE — CLAUSES FROM THE START
  ruling (2026-11-26 22:22 PT), one minute later; the Owner's
  word is final. Resolves §12.2 as reversed. Party members do
  NOT carry clauses in v1. A party member becomes
  clause-eligible only when she has a per-heroine authored
  hidden-desire line; generic (template) desire lines are
  rejected as the v1 warrant. This restores the design's
  original §12.2 scope. The 22:22 PT resolution at
  docs/design-contracts.md §12.2 stands struck through, pointed
  at the reversal entry; §3's subject field is reverted to
  Odette-only.
- CLAUSE-SOURCED DISOBEDIENCE UNDER THE VOW — AS RECOMMENDED
  (2026-11-26 22:24 PT): Owner ruling on design-contracts.md
  §12.4. Resolves §12.4. Under the Untouched vow, self-sourced
  clause-disobedience entries suspend with all self-play;
  enemy/world-sourced entries still fire and feed Temptation
  at double rate.
- CHAPTER SET AND ORDER — AS PROPOSED (2026-11-26 22:24 PT):
  Owner ruling on design-contracts.md §12.5. Resolves §12.5.
  The chapter set and order are fixed as proposed:
  Charter / Battle / Table / Body / World / Depth; every §
  citation in every UI uses this order. With this ruling,
  contracts §12 is fully resolved (Decisions 1–5); Decisions
  6–12 of the walk belong to the architecture and art-bible
  docs.
- SLINT VERSION PIN — CONDITIONAL (2026-11-26 22:25 PT):
  Owner ruling on docs/slint-android-architecture.md §5.1.
  Resolves §5.1 conditionally. The estate pin is Slint 1.19.1
  IF the Torogao Mobile feasibility test passes (the
  completion lane's gates plus an APK/AVD smoke, run on
  Torogao Mobile bumped from its proven 1.14.1 lockfile;
  evidence lane running, record at the hatch-side
  ~/workspace/slint-119-feasibility-20261126/RECORD.md), ELSE
  1.14.1, Torogao's proven lockfile. No final version is
  settled: a follow-up entry records the pin when the
  feasibility verdict lands.
- TILT INPUT — DRAG BASELINE, TILT OPPORTUNISTIC ONLY
  (2026-11-26 22:26 PT): Owner ruling on
  docs/slint-android-architecture.md §5.3. Resolves §5.3.
  Drag/pointer parallax is the baseline every build supports;
  device tilt is an opportunistic enhancement only, never
  required for any beat.
- DESKTOP SLINT SCOPE — DEV/TUNING SURFACE ONLY
  (2026-11-26 22:27 PT): Owner ruling on
  docs/slint-android-architecture.md §5.5. Resolves §5.5.
  MoonDeep's desktop Slint build is a dev/tuning surface
  only; promoting it to a shipped desktop face is a separate
  future decision.
- PACKAGE/VERSION CONTINUITY — CONTINUE THE DEMO LINE
  (2026-11-26 22:27 PT): Owner ruling on
  docs/slint-android-architecture.md §5.4. Resolves §5.4.
  The Slint shell continues the Bevy demo's version line
  under package ai.ntranch.moondeep; there is no version
  restart. Ruled ahead of the release-time decision the doc
  originally waited for.
- DOLLHOUSE SCOPE — TOWN ONLY IN V1 (2026-11-26 22:28 PT):
  Owner ruling on docs/art-bible-hoteltales-grammar.md §6.1.
  Resolves §6.1. V1 carries one dollhouse composition, the
  town. The dungeon keeps its battle presentation; a dungeon
  cross-section dollhouse is deferred until the town form is
  proven.
- GRADE PRODUCTION — LAYERED GRADE (2026-11-26 22:28 PT):
  Owner ruling on docs/art-bible-hoteltales-grammar.md §6.2.
  Resolves §6.2. One plate per location plus grade-mixed
  layers (glow, shadow, accent, atmosphere) whose mix is
  driven by the duality value from the contracts economy
  (design-contracts.md §13, the corruption tracks); not two
  painted grades. Because the grade is a layer mix, it can
  move mid-scene.
- MARKER STYLE — MINIATURE FIGURES (2026-11-26 22:28 PT):
  Owner ruling on docs/art-bible-hoteltales-grammar.md §6.3.
  Resolves §6.3. Map and dollhouse markers are miniature
  figures in MoonDeep's own proportions. Not chibi heads:
  the estate's chibi form is a separate canonical model line
  and is not borrowed as UI shorthand. With Decisions 10–12,
  all twelve Owner decisions of the 2026-11-26 walk are
  resolved; the one open thread is Decision 6's final Slint
  pin, conditional on the Torogao Mobile feasibility
  verdict.
- EMBODIMENT IN PRACTICE — THE HUCOW ROUTE (2026-11-26
  22:32 PT): Owner-commissioned mechanic, written as
  docs/design-contracts.md §14. Progression on the hucow
  route — a Body-chapter corruption track (§13.2) — crosses
  an embodiment threshold (§13.3's paired boon+cost law) that
  unlocks self-milking as an embodiment effect, not a shop
  skill or a purchase. The boon: self-milking is an action,
  in and out of battle, producing milk she gives to party
  members to heal them; skill investment, a Lust spend under
  §13.1, raises two axes — heal amount per serving and party
  members served per milking. The cost: each milking feeds a
  need pressure on the same track; overuse can fire a
  forced-need state in battle that consumes her turn in
  fixated self-milking — the §13.3 trance precedent, a turn
  lost to the body under D-1180's becoming-not-damage law,
  not a punishment debuff. During the state the player can
  milk her via a rhythm-press sequence: on-rhythm presses
  advance completion and shorten the state (a clean rhythm
  can end it within the turn's resolution); misses cost only
  progress. The state resolves only by the milking
  completing — no resist or purify shortcut. Open tuning,
  labelled undecided in §14.5: need-pressure curve and
  threshold, probabilistic vs deterministic-at-cap trigger,
  heal numbers, rhythm window, out-of-battle need pressure,
  whether purification rites vent need, and whether
  investment changes need per milking. The milk economy
  touches the Table chapter's domain without changing its
  rules.
- PURIFICATION AND NEED — NO VENTING; ACCRUAL SLOWING ONLY
  (2026-11-26 22:34 PT): Owner ruling, adopting Pax's
  recommendation, resolving the question left open in
  docs/design-contracts.md §14.3/§14.5 (now §14.6).
  Purification rites (§13.4) do NOT vent need pressure
  directly. Purification acts on the ledger: burning marks
  off the hucow track lowers the track's level, which slows
  need accrual and lowers forced-need susceptibility going
  forward. Need pressure already in the body is vented only
  by milking (voluntary or forced) and decays slowly at rest.
  Rationale: marks are a ledger, need is a body state; a
  Faith-priced direct vent would bypass the cost half of
  §13.3's paired boon+cost law — purification buys time, not
  absolution.
- EMBODIMENT DYNAMICS — THE GENERAL PATTERN (2026-11-26
  22:36 PT): Owner commission — "add in similar dynamics
  to the milking for her aligned to the other kink
  paths" — written as docs/design-contracts.md §15. The
  §14 shape is stated abstractly as six elements:
  threshold (embodiment, never a purchase), boon (an
  embodied ability genuinely useful to her/party),
  investment (Lust spend on stated axes; deepens the
  boon, never buys out of the cost), need (use feeds
  need pressure on the same track — a body state, not
  marks), fixation (overuse fires an involuntary state
  in the path's own arena, consuming her turn or scene
  agency; D-1180 becoming, not damage), resolution (only
  by the act completing; the player shortens it via an
  interactive sequence fitted to the act; misses cost
  only progress). Two standing laws: §14.6 generalized —
  purification never vents any path's need, it slows
  accrual only; and fixation never consents — a fixation
  state signs and grants nothing, consent stays outside
  (§13.6), with the Untouched vow suspending self-play
  boons and enemy/world pressure following the §12.4
  split. Paths covered: Service (boon: taking service as
  an embodied action — steady wages and the Household /
  Perfect Service party yield; axes quality and covers;
  need: to be kept; fixation: the waiting, in Table/town
  scenes — initiative consumed, kneeling/presenting —
  because the craving's object is an order-giver and
  battle already holds the track's chosen expression,
  the Yield stance; resolution: the player issues the
  household's orders in sequence) and Doll (boon: coming
  on command into the Cum-Drunk Afterglow as a battle
  action; axes potency and readiness; need: to be used;
  fixation: the offering — a battle turn consumed by
  fixated self-use/begging, and at the table the
  dialogue narrowing seized by pressure, one state in
  the track's two native arenas; resolution:
  hold-and-release timing, orgasm control being the
  track's training grammar; vow note: the self-play boon
  suspends under Untouched, enemy/world pressure follows
  §12.4). Dairy is §14, the worked exemplar, referenced
  not duplicated. The tracks doc's shelf candidates
  (Oral, Bondage, Exhibition, Feet) get no dynamics:
  not yet paths — §15.4 makes the six-element pattern
  their admission test at authoring time. Tuning for
  §15 is listed once, globally, as open (§15.5).
- HEROINE RENAME — ODETTE→SOLENNE, ODILE→UMBRA (2026-11-26
  22:39 PT): Owner ruling — the heroine's outer identity is
  renamed **Solenne**, her inner identity **Umbra**; the
  O-pair with its shared D was too confusable to keep
  straight. Governing text in docs/design-contracts.md,
  docs/art-bible-hoteltales-grammar.md, and
  docs/slint-android-architecture.md now uses the new names;
  the rename amendment at the head of design-contracts.md
  carries the mapping. Dated entries in this log and quoted
  Owner words keep the names they were written with — the
  NAMES entry (2026-10-26) above stands as the record of the
  original naming. File paths, package ids, code identifiers
  (including the `odile-first` clause slug), and artefact
  names are not renamed.
- NEED PRESSURE — VISIBLE; DETERMINISTIC AT CAP
  (2026-11-26 22:40 PT): Walk part 2, Decision 13. Need
  pressure is telegraphed — the player reads it as it
  builds — and at the cap fixation fires deterministically
  at her next turn in its arena; there is no probability
  roll. Below the cap, enemy/world triggers raise pressure
  faster on high tracks: susceptibility is a property of
  pressure gain, never of fire chance. Written as
  docs/design-contracts.md §15.6, resolving the trigger
  items in §14.5/§15.5.
- FIXATION — ARENA-ONLY FIRING (2026-11-26 22:40 PT):
  Walk part 2, Decision 14. Pressure exists everywhere
  (decaying at rest, §14.6) but a forced state fires only
  in its path's own arena — battle for Dairy and Doll,
  the table for Service. At cap outside the arena she is
  visibly distracted, in portrait and dialogue, and the
  state waits: entering the arena at cap is the player's
  chosen consequence. §15.6.
- NEED FEED — PROPORTIONAL TO OUTPUT (2026-11-26
  22:40 PT): Walk part 2, Decision 15. Investment raises
  the ceiling on a path's output axes; the need feed is
  proportional to the output actually produced by a use.
  Investment never reduces the per-unit price of the
  body. §15.6.
- CROSS-TRACK PRESSURE — GAIN, NOT STOCK (2026-11-26
  22:41 PT): Walk part 2, Decision 16. Pressure stocks
  never transfer between tracks — no bleed, no overflow,
  no shared pool. Cross-talk is through gain only: while
  one fixation is live, every other track's pressure gain
  rises. §15.6.
- SERVICE FIXATION — NO BATTLE EXCEPTION (2026-11-26
  22:41 PT): Walk part 2, Decision 17. The waiting fires
  only at the table; it never takes a battle turn. Battle
  can load Service pressure to cap (enemy pressure under
  §12.4, Decision 16 gain cross-talk), and the fixation
  then fires on her return to the table. The Yield stance
  remains a chosen tactic, not a fixation. With Decisions
  13–17, walk part 2 is complete: every design-shape item
  in §14.5/§15.5 is resolved (§15.6, §14.6); only numeric
  tuning remains open. §15.6.
- UMBRA'S CONDITIONING — THE CORRUPTER IS HER; SHE
  WORKS THE NEGLECTED (2026-11-26 22:48 PT): Owner
  commission 22:46 PT, Decision 18 ruled 22:48 PT. No
  external corrupter exists: Umbra — Solenne's own inner
  identity — seduces/conditions party members to further
  Solenne's Lust accrual and corruption down particular
  paths when conditions go unmet. The opening is
  NEGLECT: boons (milk servings, Afterglow, service) are
  finite per cycle, each member carries an attention
  condition, and a member starved while others are fed
  is opened to conditioning; equitable distribution is
  the defence. Conditioning is keyed to ONE kink path by
  the member's affinity (discovered through her
  attention — not a hidden-desire line, no clause record)
  and deepens in stages earned through scenes, never
  bought. Engaging a scene is the player's choice every
  time: it writes marks on SOLENNE's tracks (she acted
  through them), advances her corruption on that path,
  feeds her Lust accrual, and deepens the conditioning.
  Each conditioned member carries one standing benefit
  tied to their path (accrual or boon amplification);
  benefits stack across paths, never doubled on one.
  Costs run through ruled machinery only: pressure GAIN
  rises while any member is conditioned (Decision 16
  model), each conditioned member raises the others'
  susceptibility (cascade — neglect compounds), and
  partner/world-sourced scene entries feed Temptation
  at the double rate under the Untouched vow (§12.4
  split). At sufficient depth a conditioned member may
  stand at the town harvest as a clause PROPOSER —
  Umbra speaking through them; proposer is not subject,
  and Decision 2 (Solenne-only subjects in v1) stands
  untouched. Consent guardrails are hard law:
  conditioning shapes desire and opportunity, is NOT
  mind control, and never overrides a refusal; a
  member's no closes their route unpriced — no penalty
  beyond the lost route, no mark for the refusal — and
  "fixation never consents" applies symmetrically (a
  conditioned state grants Solenne nothing by itself).
  Open tuning: imbalance measure/thresholds, stage
  counts, benefit magnitudes, cascade rates. VISIBILITY
  of conditioning to the player is an Owner decision
  pending, deliberately unruled here. Written as
  docs/design-contracts.md §16.
- CONDITIONING VISIBILITY — TELEGRAPHED IN UMBRA'S
  REGISTER (2026-11-26 22:48 PT): Decision 19.
  Conditioning progress is visible to the player,
  rendered in the black/teal minimal register — Umbra's
  UI grammar creeping into the conditioned member's
  portrait/UI treatment, deepening with stage — while
  Solenne's parchment register stays innocent of it.
  Rationale: the legibility law (Decision 13 — pressure
  visible, caps deterministic) applies to conditioning;
  hidden conditioning would make the §16.2 equity defence
  unplayable and read as the game cheating. Resolves the
  §16.8 open item in place. §16.9.
- CONDITIONING DECAY — SUSTAINED EQUITY IS THE CURE
  (2026-11-26 22:49 PT): Decision 20. Sustained
  equitable attention to a conditioned member decays
  their conditioning stages; the same fairness that
  prevents the §16.2 opening also closes it. Two
  explicit negatives: purification does NOT decondition
  (rites act on Solenne's ledger of marks, not on
  another person's desire — §14.6 logic), and
  conditioning is NOT permanent. Decay rates are numeric
  tuning (§16.8). §16.10.
- SLINT VERSION PIN — FINAL: 1.19.1 (2026-11-26 23:30 PT):
  Decision 6, final resolution of the 22:25 PT conditional
  ruling on docs/slint-android-architecture.md §5.1. The
  Torogao Mobile feasibility lane returned
  FEASIBLE-WITH-CHANGES (record: hatch-side
  ~/workspace/slint-119-feasibility-20261126/RECORD.md), so
  the estate pin is Slint 1.19.1. The four changes, landed
  on Torogao Mobile branch pax/torogao-mobile-20261126
  (commit a460c7b) with the completion lane's gates at
  baseline parity (core 59/59, facade 13/13, workspace 440
  passed / 1 pre-existing torogao-format jsonfmt failure,
  clippy + fmt clean, APK/AVD smoke pass): (1)
  torogao-mobile-slint slint/slint-build pinned =1.19.1,
  no code changes; (2) torogao-tui ratatui =0.29.0 →
  =0.30.2; (3) vendored fontique 0.12.0 patch —
  fontconfig-dlopen added to its system feature; (4)
  vendored bindgen 0.73.2 patch — syn requirement narrowed
  to "2". Both patches drop-when-fixed upstream. Cost:
  APK +12.3% (52,511,283 B vs 46,772,787 B at 1.14.1),
  from skia-safe 0.89 → 0.157. §5.1's conditional wording
  is struck in place; A1's brief takes pin 1.19.1.
- TRACK RENAME — SERVICE → SLAVE (2026-11-27 00:48 PT):
  Owner ruling — the Service track is renamed the **Slave**
  track and reframed as what it always matured into: a
  **consensual total power exchange**, chosen by her,
  negotiated, and sustained by her continuing choice; the
  craving is for the arrangement itself. Governing text in
  docs/design-conditioning-tracks.md (§4.2) and
  docs/design-contracts.md (§15.2, the §15.6 decision
  statements, the §9 gates) now uses the new name; the
  rename amendment at the head of design-contracts.md
  carries the mapping. Mechanics keep their names (take
  service, the Yield stance, Household / Perfect Service).
  Quoted Owner words keep the old name.
- FOURTH TRACK — BONDAGE ADMITTED FROM THE SHELF
  (2026-11-27 00:48 PT): Owner ruling — "definitely make
  bondage one." Bondage leaves the extension shelf and
  stands as the fourth conditioning track: spec at
  docs/design-conditioning-tracks.md §4.4 (Track
  interactions renumbered §4.5, the extension template
  §4.6), dynamics at docs/design-contracts.md §15.7,
  authored against the §15.1 six-element pattern in full.
  Admission followed the shelf's own order: Solenne's
  per-heroine hidden-desire line written first, at §4.4's
  head — the stillness she performs as discipline, craved
  as imposed rest. The boon is the Anchorhold: bound to a
  fixed point she cannot be moved, knocked down, or
  interrupted — restraint turned to the party's fixed
  point. Remaining shelf: Oral, Exhibition, Feet.
- FIFTH TRACK — BREEDING ADMITTED NEW (2026-11-27
  01:03 PT): Owner ruling — she is driven by lust to be
  cum into by enemies, which blesses them massively; she
  becomes "pregnant" with an ethereal nephilim that
  manifests at the quickening rite to bestow a blessing
  or a lustful event advancing her kink path a great
  deal, scaled by the conception count. Breeding was
  never a shelf candidate; it enters on Solenne's
  hidden-desire line (tracks §4.5 head — the vessel kept
  unused, craved as used; the stop-deciding root shared
  with Bondage). Spec at docs/design-conditioning-tracks.md
  §4.5 (Track interactions renumbered §4.6, extension
  template §4.7), dynamics at docs/design-contracts.md
  §15.8, authored against the §15.1 six-element pattern:
  boon = the enemy's blessing + the charged gestation;
  investment = receptivity / vessel depth; fixation =
  the presenting (battle); resolution = the quickening
  rite and the manifestation. The nephilim is a
  manifestation only — never a child, never a body,
  never a party member; the boundary is written into
  §4.5. Two corruption endpoints as the track's ending
  flags: *The Inversion* (Umbra outer, Solenne inner;
  vow lapses by the keeper changing) and *The Reprieve*
  (the subjugation — both identities subjugated,
  blissfully blank, an obedient pleasure doll to their
  owner; a permanent reprieve from deciding). §16.2's
  boon-supply enumeration gains the nephilim's blessing.
  Remaining shelf: Oral, Exhibition, Feet.

- TRACK REPLACED — DOLL → BRAINWASHED (2026-11-27
  01:08 PT): Owner ruling, verbatim: "brainwashed
  replaces doll." The Doll track is replaced by the
  **Brainwashed** track: spec at
  docs/design-conditioning-tracks.md §4.3, dynamics at
  docs/design-contracts.md §15.3, authored against the
  §15.1 six-element pattern. The reframe: her
  hidden-desire line is the wish to stop thinking —
  the blankness she rehearses as discipline, craved as
  imposed emptiness (Bondage's stop-deciding root
  carried inward; *The Reprieve* is this track's deep
  country). Kept from Doll, re-read: coming on command
  into the Cum-Drunk Afterglow (the blank dropping in
  on command), the fixation "the offering" (battle +
  table), the hold-and-release resolution, dialogue
  narrowing, the potency / readiness investment axes.
  Dropped: the install's object — *being used*
  survives as method, not object; the craving's object
  is *being emptied* — and the "demo doll" wording.
  Endings: *The Emptied* vs *The Mesmerist*. Amendment
  (Owner, 2026-11-27 01:10 PT): the track's last gate
  — its tier-4+ terminal state — is named **Blank**;
  she doesn't just reach a tier, she reaches Blank.
  *The Reprieve*'s gate is expressed through it:
  Breeding dominant *and* Brainwashed at Blank
  (contracts §15.8). Tier mechanics unchanged. NOT
  renamed: the dollhouse (Decision 10 — a place, town
  only in v1), and the word Doll stands in quoted
  history and dated decision records (Decision 14's
  enumeration, §15.5's resolved items) as their
  record. Remaining shelf: Oral, Exhibition, Feet.

- WALK CLOSURE — BONDAGE CHOICES CONFIRMED + SNAPSHOTS
  REFRESHED (2026-11-27 01:06–01:08 PT): the three
  choices flagged by the Slave/Bondage authoring lane
  were walked and ruled. (1) Bondage's boon is the
  **Anchorhold**, confirmed as authored —
  escape-artistry stays the Slipknot skill and the
  hireable escape-test economy, not the boon; the
  both-boons alternative was not taken. No text
  change. (2) Bondage's arena is **battle**,
  positionally, and §15.7 carries it as authored —
  Decision 14's dated enumeration is NOT amended. No
  text change. (3) The two dated founding snapshots —
  skills/moondeep/SKILL.md and .ai/memory/current.md —
  ARE refreshed to current canon (Solenne / Umbra;
  five tracks: Dairy, Slave, Brainwashed, Bondage,
  Breeding), each carrying a dated refresh note; the
  founding text survives in git history.

- WALK CLOSURE — BREEDING'S SIX FLAGGED CHOICES
  (2026-11-27 01:27–01:37 PT): the six choices flagged
  by the Breeding authoring lane were walked and ruled.
  (1) **Advancement target — AS AUTHORED, confirmed:**
  the nephilim's lustful-event advancement lands on her
  **dominant track**, ties break to Breeding, written
  as marks — Decision 16 untouched (contracts §15.8).
  (2) **Enemy blessing — AS AUTHORED, confirmed:** the
  full blessing — healed whole, might/ward up,
  fear/charm immunity — for the remainder of that fight
  only (contracts §15.8). (3) **Arena — OWNER
  AMENDMENT:** battle + table. At table she can present
  to vent Need, but the table writes **no conceptions**
  — no enemy blessing, no gestation charge; battle is
  the only place conceptions are written (contracts
  §15.8, tracks §4.5). (4) **Third ending —
  OWNER-AUTHORED:** alongside *The Inversion* and *The
  Reprieve*, a **positive ending** — verbatim: "for
  breeding a positive ending is that she comes to have
  a blessed womb that can trigger gestation from men or
  Women and is ordained as a saint and granted
  permission to travel to the various headquarters of
  her order to be bred to hearts content to afford the
  blessings of the neohilim on her order". The blessed
  womb (gestation triggerable by men or women —
  conception sources widen beyond enemies), ordination
  as a saint, licensed pilgrimage to the order's
  headquarters, bred to her heart's content, the
  nephilim's blessings spread through the order
  (contracts §15.8, tracks §4.5). Working name *The
  Blessed Womb* is **Pax's proposal, flagged, not
  ruled**; **no gate was ruled** — the gate is an open
  tuning item, none invented. (5) **Vow split — AS
  AUTHORED, confirmed:** Decision 4 applied — the
  voluntary receive suspends the Untouched vow
  (self-sourced); enemy finishers suffered still write
  conceptions, the vow holds, Temptation feeds at the
  double rate (§12.4) (contracts §15.8). (6)
  **Manifestation timing — OWNER-AUTHORED, replaces
  the admission draft's armed/rite-only timing:**
  verbatim: "every time she's bred the nephilm
  gestation speeds up - it requires faster and more
  Complex intervention and if failed then it blesses
  the enemy party if it doesn't meet appearance
  requirements and isn't consecrated then the next
  battle it gestates even faster". Each conception
  **accelerates** the gestation (speed, not only
  charge); the manifestation, when due, demands the
  quickening rite as an intervention **faster and more
  complex each time**; a **failed intervention blesses
  the enemy party**; unmet appearance requirements or
  unconsecrated ground **defers** it, and the next
  battle it gestates **even faster** (compounding). The
  ethereal-only nephilim boundary and the rite's
  ordered steps stand (contracts §15.8, tracks §4.5).
  With this walk, all five tracks' flagged choices are
  closed; only numeric tuning remains.

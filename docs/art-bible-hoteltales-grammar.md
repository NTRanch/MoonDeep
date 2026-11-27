# Art Bible — the Hotel Tales Grammar, Translated to MoonDeep

**Status:** Whole-game art direction commissioned by the Owner,
2026-11-26: MoonDeep's art style is reverse-engineered from *Hotel
Tales* (TopHouse) at the level of **visual grammar** — how the
reference renders, frames, lights, and presents — and re-authored as
MoonDeep's own bible. The grammar evidence is the studio's read of the
reference's public screenshots (Pax's observed grammar, recorded in
§1 verbatim as the evidence base for this bible).

**The Tier A line (binding).** What transfers is grammar: rendering
treatment, framing, palette structure, UI registers, motion norms.
What does **not** transfer: any character, composition, costume,
location design, line of text, logo, or asset from the reference. No
frame of the reference is traced, rotoscoped, or used as an
underdrawing. MoonDeep's scenes are composed from MoonDeep's own
places (the moonwell, the town, the shrine, the dairy barn, the
manor, the bathhouse, the dungeon) and MoonDeep's own cast.

**Standing rules this bible sits under.** The texture ladder
(.ai/memory/decisions.md, standing studio rule): build and test at
the highest quality first — lossless masters, full resolution — then
step down incrementally, measuring at each step; the shipping floor
is set by eye, one tier above the step that stops cutting it. The
estate visual-evaluation doctrine: art is gated by expected-vs-seen
comparison at judging size, never by numeric proxies alone.

**Amendment 2026-11-26 22:28 PT — Decision 10 ruled:
dollhouse scope for v1.** V1 carries one dollhouse
composition — the town. The dungeon keeps its battle
presentation; a dungeon cross-section dollhouse is deferred
until the town form is proven. §6.1 is recorded resolved.

**Amendment 2026-11-26 22:28 PT — Decision 11 ruled:
layered grade.** Scenes ship as one plate per location plus
grade-mixed layers — glow, shadow, accent, atmosphere — whose
mix is driven by the duality value from the contracts economy
(design-contracts.md §13, the corruption tracks); not two
painted grades. Because the grade is a layer mix, it can move
mid-scene. §6.2 is recorded resolved.

**Amendment 2026-11-26 22:28 PT — Decision 12 ruled: marker
style.** Map and dollhouse markers are miniature figures in
MoonDeep's own proportions — not chibi heads. The estate's
chibi form is a separate canonical model line and is not
borrowed as UI shorthand. §6.3 is recorded resolved.

**Amendment 2026-11-26 22:39 PT — heroine rename.** The
heroine's outer identity is renamed **Odette → Solenne** and
her inner identity **Odile → Umbra** (Owner ruling; the full
amendment and mapping are recorded at the head of
docs/design-contracts.md). This bible's governing text — the
two registers, the palette token sets, the identity lock —
now reads Solenne and Umbra. Dated entries keep the names
they were written with.

---

## 1. The observed grammar (evidence)

From the reference's public screenshots, the studio records:

1. **Rendering.** Painterly anime illustration: soft airbrushed
   shading with smooth value transitions, and glossy specular
   highlights on skin — skin reads lit and slightly luminous, never
   flat-cel.
2. **Faces.** Large expressive eyes with saturated colored irises,
   heavy lash lines, and colored eyeshadow/blush washes used as
   expression and state, not just makeup.
3. **Costume.** Ornate detailing as the default register: gold trim,
   gems, layered fabrics, small worked details (clasps, chains,
   embroidery) carrying character identity.
4. **Framing.** Full-screen visual-novel scene framing: characters
   large in frame, over softly blurred painterly interiors —
   depth-of-field separation between the character plane and the
   world plane.
5. **Palette.** A warm amber / burgundy / cream base world, lit like
   candlelight and old wood, with teal-cyan glow accents reserved
   for magic, signage, and eyes.
6. **Location view.** A dollhouse cross-section: cutaway rooms
   stacked in one tall composition, chibi-head character markers
   showing who is where, and a circular day/time medallion HUD in
   the corner.
7. **Dialogue UI, two registers.** A *standing* register — a
   parchment panel with torn ornate edges, serif text, a dark
   nameplate — and a *close-up* register — a minimal translucent
   bottom bar that gets out of the art's way.
8. **Motion.** Animated scenes are the norm, not the exception —
   including animated background characters; the world breathes
   behind the dialogue.

## 2. The translation — MoonDeep's two registers

The reference's warm-base-with-teal-glow palette structure maps onto
MoonDeep's subject exactly: **the duality becomes chromatic.** The
game is about two selves in one body, so the palette is split into
two registers that share one world, and the scene's grade — which
register it leans toward — is a readout of who is ascendant.

| Element | Solenne register (the outer self) | Umbra register (the inner self) |
|---|---|---|
| Light | Warm amber, candlelight, daylight through shrine glass | Cool shadow, moonlight, teal-cyan glow sources |
| Base palette | Cream, burgundy, candle gold | Black-plum, deep violet shadow, ink |
| Accent | Gold trim, warm gems (amber, garnet) | Teal-cyan glow (eyes, motes, moonwell light), silver |
| Skin rendering | Airbrushed warm, soft specular | Same airbrush grammar, cooler key light, stronger glow rim |
| Costume register | The proud knight dressed by the ornate rule: worked gold trim, layered fabric, heraldic detail | The same silhouette re-dressed: darker fabrics, silver and teal work, details loosened, undone, or re-purposed |
| Where it rules | Town by day, the church, standing dialogue, the vow's surfaces | Subspace, the moonwell, night, close-up scenes, Depth's surfaces |

Rules that keep the two registers one game:

- **One rendering grammar, two lightings.** Both registers use the
  identical airbrush/specular/eye grammar of §1.1–1.2. Umbra is not
  a different art style; she is the same girl under the other light.
  A same-scene Solenne/Umbra pair must read as one world in two
  registers — this is the bible's primary gate (§5).
- **The grade is state, not decoration.** The mix between registers
  in any scene is driven by game state — Depth tier, live Umbra
  clauses, subspace, the Succumb band — through the shell's grade
  parameter (docs/slint-android-architecture.md). Art supplies the
  two graded variants (or the layered elements the grade mixes);
  it never decides the mix.
- **Teal-cyan glow is rationed.** Per §1.5, glow marks the uncanny:
  Umbra's eyes, Whisper Motes, moonwell water, trigger moments. If
  everything glows, nothing does.

## 3. Element-by-element mapping

**Characters (§1.1–1.3).** Solenne and Umbra are painted in the
reference's rendering grammar: airbrushed shading, glossy skin
specular, large saturated eyes with heavy lash lines. Eyeshadow and
blush washes are **state instruments**: blush depth tracks the Lust
band; Umbra's eyeshadow register deepens with Depth tier; the tracks
doc's expression sets (glazed, heart-eyed, bliss states at the
studio's ruled expression bar) are painted as overlay sets, not
separate portraits. Costume follows the ornate rule — gold trim,
gems, layered fabrics — applied to MoonDeep's own costume lines: the
knight's dress uniform, and per track, the presentation stages
(tracks doc §3: **3 visual stages per track, early / set / deep**)
re-costumed in the ornate-detail register: the Dairy stages' fitted
work clothes gain worked trim and stage-marking tailoring; the
Service line runs ribbon collar → leather collar → named collar
over the uniform line; the Brainwashed line's toy-belt and softer portrait
treatments. Stage changes are presentation states in the contract
system's queue machinery (design-contracts.md §4.2, PRESENTATION) —
they land on day boundaries, dressed, never as mid-scene swaps.

**Scenes and framing (§1.4).** Dialogue and scene work uses the
reference's full-screen VN framing: character large in frame,
background a painterly interior or exterior painted soft, with
depth-of-field separation between planes. Backgrounds are painted
as **plates with depth layers** (near / mid / far) so the shell can
parallax them (Doc 3), and are painted at master resolution per the
texture ladder. MoonDeep's places in this grammar: the moonwell
grotto (the Umbra register's home plate — black water, teal glow,
pendulum shadow), the shrine and church (warm stone, candle gold),
the town street and inn, the dairy barn, the manor interior, the
bathhouse, and the dungeon's stilling points.

**The dollhouse (§1.6).** Location navigation is a dollhouse
cross-section: the town (and later the dungeon) rendered as stacked
cutaway spaces in one composition — shrine above, street and shops
at grade, the moonwell below — with chibi-head markers for the
party and known NPCs, and a **circular medallion HUD** carrying the
day clock: day count, phase (morning / afternoon / evening / night),
and, while sworn, the Temptation needle's tremble rendered on the
medallion's rim (the one gauge in the game that trembles — tracks
doc §5). The dollhouse is the map, the schedule, and the craving
board at once: a room where a craving can be satisfied pulses its
marker in the Umbra register.

**Dialogue UI (§1.7).** The two registers map to the two selves:

- **Parchment register (standing scenes):** a parchment panel with
  torn ornate edges, serif text, a dark nameplate — the default for
  town and standing dialogue, and the **contract ledger's native
  surface**: the ledger screen and negotiation scenes are parchment
  documents, clauses set as numbered articles with their § citations,
  the proposer's name in the nameplate position, a seal-space where
  the signing mark lands. Solenne's register owns paperwork.
- **Minimal register (close-up scenes):** a translucent bottom bar,
  name and one or two lines, nothing else — reserved for close-up
  framing: trance and subspace scenes, clause-*signing* moments,
  Succumb-band beats, mirror moments. Umbra's register owns
  closeness. A signing scene plays in the minimal register over the
  close-up, and the signed clause then appears in the ledger in the
  parchment register — the game's two papers for its two selves.

**Motion (§1.8).** Animated scenes are the norm in MoonDeep too:
background characters move in town plates, shrine pendulums swing,
moonwell water glows and drifts, Whisper Motes swarm from Depth 3.
The motion model — layered sprites, property animation, authored
beats, no shipped video — is specified in
docs/slint-android-architecture.md; this bible's rule is only that
**stillness is a choice, never a default**: a scene ships animated
or the record says why not.

## 4. Production rules

1. **Masters at the ladder's top.** Every plate, portrait, and layer
   is authored and banked at full master resolution, lossless; step-
   downs are measured derivatives, never new masters.
2. **Layered authoring for the animation model.** Characters are
   authored as the Doc 3 layer stack from the first stroke —
   background plate / mid props / body base / costume layer / hair
   (back, then front) / expression overlay set / state-wash overlay
   (blush, eyeshadow) / glow FX / foreground vignette — each layer a
   separate master. A flattened character painting is a defect, not
   a shortcut: it cannot breathe, blink, sway, or change expression,
   and the shell's whole animation model is layer transforms.
3. **Palette tokens.** Named tokens, shared by art and UI: the
   Solenne set (cream, burgundy, candle gold, warm amber), the Umbra
   set (black-plum, deep violet, teal-cyan glow, silver), and shared
   neutrals (parchment, ink). Token hex values are tuning: proposed
   at first use, adjusted at the keeper gate, and recorded here when
   they settle — they are estate values, never sampled from the
   reference.
4. **Typography character.** Parchment surfaces take a high-contrast
   serif with old-style figures (§ numbers must read as citations);
   system UI takes a clean sans. Type is chosen by character, not
   copied from the reference's faces.
5. **The § citation is a visual object.** Clause numbers render in
   the parchment register's citation style everywhere they appear —
   ledger, battle log, negotiation — so the player learns to *see*
   a citation the way they see a nameplate.
6. **Identity lock still governs.** Solenne/Umbra art passes the
   studio's identity discipline (silhouette, palette, face/body
   proportions locked against the canonical references) before
   detail work; this bible sets the *rendering grammar*, never a
   new face.

## 5. Acceptance — the style gate

A scene, portrait set, or UI surface is admitted when:

- Judged at judging size against §1's grammar, item by item:
  airbrush + specular rendering, eye grammar, ornate costume
  detail, depth-of-field framing, palette structure, correct UI
  register.
- The **two-register test**: the same scene rendered in both
  registers reads as one world under two lights — same geometry,
  same girl, different ascendancy.
- The **negative test**: nothing in the frame is the reference's —
  no character, composition, costume, or location design survives
  comparison with the reference's screenshots. Grammar yes;
  artifacts no.
- Layer completeness: the asset arrives as the §4.2 stack, at
  master resolution, with its step-down derivatives measured.

## 6. Open decisions

1. **Dollhouse scope for v1:** town only, or town + first dungeon
   floor? Recommendation: town only — the dungeon's cross-section
   is a second composition and the town proves the form. Decider:
   Owner.
   **RESOLVED 2026-11-26 22:28 PT (Decision 10), as
   recommended:** v1 carries one dollhouse composition — the
   town. The dungeon keeps its battle presentation; a dungeon
   cross-section dollhouse is deferred until the town form is
   proven.
2. **Graded variants vs layered grade:** scenes can ship as two
   painted grades (Odette/Odile) or as one plate + grade-mixed
   layers. Recommendation: layered grade (Doc 3's model) — two
   painted grades double the plate budget for every location.
   Decider: Owner, with the shell lane's cost evidence.
   **RESOLVED 2026-11-26 22:28 PT (Decision 11), as
   recommended:** layered grade. One plate per location plus
   grade-mixed layers — glow, shadow, accent, atmosphere —
   whose mix is driven by the duality value from the
   contracts economy (design-contracts.md §13, the
   corruption tracks). Not two painted grades. Because the
   grade is a layer mix, it can move mid-scene.
3. **Chibi marker style:** the dollhouse markers in the reference
   are chibi heads; MoonDeep's marker set (head icons vs miniature
   figures) is unset. Recommendation: miniature figures in the
   game's own proportions — the estate's chibi form is a separate
   canonical model line and mixing it into the map invites
   confusion. Decider: Owner.
   **RESOLVED 2026-11-26 22:28 PT (Decision 12), as
   recommended:** the markers are miniature figures in the
   game's own proportions. Not chibi heads: the estate's chibi
   form is a separate canonical model line and is not borrowed
   as UI shorthand.

With Decision 12, §6 is fully resolved: Decisions 10–12 are
all ruled. That completes the 2026-11-26 decision walk — all
twelve Owner decisions are resolved across the contracts,
architecture, and art-bible docs. The one open thread is
Decision 6's final Slint pin, which remains conditional on
the Torogao Mobile feasibility verdict (see
docs/slint-android-architecture.md §5.1).

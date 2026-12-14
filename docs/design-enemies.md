# Enemies — the Bestiary: Kink-Trigger Design for MoonDeep

**Status:** Design authored 2026-11-27 (Owner commission, 03:01 PT:
"enemies can be mix of male presenting, female slutty attractive
presenting as representations of different kinks, and monsters that
have hypnotic / kink related effects like in hachina or any of the
games where enemies can trigger kinks in the heroine").

**Branch:** `pax/moondeep-enemies-20261127`, off design tip
`b955009`. This doc amends nothing in design-contracts.md or
design-conditioning-tracks.md; where it needs more than those docs
rule, it says **PROPOSAL** and cites the decision it would touch.

**Amendment 2026-11-27 03:46 PT (Owner ruling).** The Owner
ruled: "enemy actions can and do trigger such an overwhelming,
addicting overpowering solenne abandons reason more as she
becomes more susceptible, revealing her increasingly progressing
kink(s) corruption." This amends this doc's Solenne-side refusal
line (§4, struck there with its replacement) and the gain-only
framing of susceptibility (§1, §2.2, §2.3, §5): for **Solenne
only**, susceptibility is now two coupled, visible quantities —
pressure **gain** and **reason erosion** (contracts §15.9).
Party members are untouched by this amendment; the party-side
question in design-party.md §4 remains separately open.

**Reference census.** A studied copy of **Hachina** (HACHINA
ver.1.12 / 32-bit v1.9, Unity) sits in the estate RE library on
primo (`~/.local/share/ntranch/remakes/originals/Hachina/`). It was
censused statically for this doc — assembly identifiers only, no
assets extracted, nothing run. Its enemy-effect grammar, at the
mechanism level:

- **Hypnosis is a dedicated system with several delivery
  channels:** a beam (`HypnoBeam`), a ring/body field
  (`HypnoRingBodyManager`), a wave (`PlayHypnoWaveSE`), and a
  pulse (`PlayhypnoPulseSE`) — gaze, aura, sound, and rhythm as
  separate routes into the same state.
- **Resistance is a seal that cracks progressively:**
  `PlayHypnoSealCrackSE`, `BreakHypnoSeal`, `RebuildHypnoSeal` —
  hypnosis works on a breakable ward, and the ward can be rebuilt.
  One variant is flagged irresistible (`PlayHypnoUnresistableSE`).
- **Binds are per-enemy scripted sequences with pattern tables:**
  `BIND0`–`BIND7` (with resistance variants, e.g. `BIND1RES`),
  eye-bondage binds (`BIND_EYEBONDAGE1–3`), and a named bind
  encounter per enemy type — `BindMale1`, `BindDoll1/2`,
  `BindMonk1/2`, `BindVine1/2`, `BindSporeking2`,
  `BindPrisonweb`, `BindChoen1/2`, `BindKuyo1/2`, `BossHachina` —
  with each enemy mapped to its bind's message pattern
  (`EnemyIDToBindMessagePattern`). Enemies also carry a latent
  state the game tracks (`EnemyPotentialState`).

What MoonDeep takes from this is grammar, not content: multiple
hypno channels, per-enemy scripted kink sequences keyed to the
enemy's identity, and resistance that erodes visibly instead of
rolling dice. MoonDeep's own laws (below) decide what those
channels are allowed to *do*.

---

## 1. The laws every enemy is built under

Enemies do not get their own physics. Every effect in this doc
runs on machinery already ruled in design-contracts.md:

- **Battle-Lust** (tracks doc §2): enemy lust-channel attacks
  raise Lust (0–100, per expedition, never decays in the field;
  relieved only by town services). This is the enemy's basic
  weapon on the wanting side.
- **Enemy imprint** (tracks doc §2; contracts §9 `trance-tuition`,
  §12.3): an enemy's track-specific lust moves condition her at
  the **enemy rate (10/interval)** when the fight is won while she
  spent turns tranced/exposed; the imprint is harvested in town,
  and until cleansed it carries *their* trigger variant. Losing,
  or winning untranced, is the player's first counterplay.
- **Need pressure from enemy sources** (contracts §12.4, §15.6
  Decisions 13–17): enemy and world triggers feed a track's need
  pressure. ~~Susceptibility is a property of pressure **gain**,
  never of fire chance (Decision 13);~~ **Amendment 2026-11-27
  03:46 PT:** for Solenne, susceptibility is two coupled, visible
  quantities — pressure **gain** (Decision 13's shape, unchanged)
  and **reason erosion** (contracts §15.9). As her marks and
  conditioning tiers accumulate, matching enemy triggers gain
  compulsion strength: pressure only at low susceptibility, and
  past named tier thresholds, **overwhelm** — she acts on the
  triggered kink despite herself. There is still no fire-chance
  roll: overwhelm is a deterministic threshold state, telegraphed
  like pressure itself. The feed is proportional to
  the output actually produced (Decision 15); pressure stocks
  never transfer between tracks — cross-talk is gain only, and
  rises while any fixation is live (Decision 16).
- **Fixation fires only in its path's arena** (Decision 14).
  Battle is the ruled arena for **Dairy, Brainwashed, Bondage,
  and Breeding**. **Slave's battle exception is denied**
  (Decision 17): battle can load Slave pressure to cap, and the
  waiting then fires on her return to the table. At cap outside
  the arena she is visibly **distracted** — telegraphed, never an
  ambush.
- **The vow split** (§12.4): enemy-sourced entries still fire
  under the Untouched vow and feed Temptation at the **double
  rate**. Enemies are the world's route into a vowed girl; the
  vow prices that route, it does not close it (§15.8).
- **Fixation never consents** (§15.1, §16.7): a fixation state
  consumes her turn or her scene agency; it signs nothing and
  grants nothing. ~~An enemy who exploits a live fixation acts
  under the ordinary battle rules, not under anything the state
  gives him (§15.3, §15.8).~~ **Amendment 2026-11-27 03:46 PT:**
  an enemy trigger at deep reason erosion can also create an
  **overwhelm** state, distinct from fixation (contracts §15.9):
  she acts on the triggered kink despite herself, and the act
  feeds need back (the craving loop, §15.9). Overwhelm still
  signs nothing and grants no agreement — it compels the kink
  act, never consent to a clause, a scene's terms, or anyone's
  claim on her.
- **Paired thresholds** (§13.3): embodiment raises her battle
  trigger susceptibility — certain hits and field effects can
  trigger her mid-battle, costing a turn to trance. Enemies are
  authored to be the "certain hits" that law already names.

---

## 2. The three enemy classes

### 2.1 Class A — male-presenting enemies

**Fiction.** The field's ordinary dangers wearing the setting's
faces: labourers, deserters, fallen monks, householders with
appetites — men whose threat is hands, weight, and finishing.
Canon already gives this class its two load-bearing roles:
the grappler (contracts §9 `yield-covenant`: grapple-received is
a ruled battle event) and the Breeding finisher (§15.8: the
enemy act is male by the track's definition, and the payout
flows to him). This class is the body of the bestiary: it does
things *to* her, in the open, under battle rules.

**Visual grammar.** Solenne-register palette read from the
shadow side — warm ambers and burgundy gone muddy, candle-gold
dulled to brass. No teal: this class has no uncanny of its own.
Silhouettes are mass-first (shoulders, hands, grip), drawn in
MoonDeep proportions (Decision 12).

**Mechanical identity.** Contact channel. Grapples, holds,
finishers. Their kink kits are physical: they raise Lust on the
lust channel, feed the pressure of the track their act belongs
to, and — for Breeding — they are the only class whose finishing
writes a conception. They do not hypnotize; when a male-presenting
enemy needs a hypno effect, it arrives as equipment or blessing
(a mesmerist's pendulum, a spore blessing), never as a native
power. **(PROPOSAL: the "no native hypno" class rule is this
doc's authoring discipline, not ruled canon.)**

### 2.2 Class B — female-presenting enemies: the kink embodiments

**Fiction.** Each is a woman who has gone all the way down one
path and come back up its far side as its priestess: what Solenne
is becoming, finished, and recruiting. They are attractive and
they present *slutty* by the Owner's commission — the kink worn
proudly, as uniform and advertisement at once. In the fiction
they are the paths' living proof and its temptation in person:
not monsters wearing a kink, but the kink with a face, a voice,
and an opinion about Solenne's. Where Class A does things to her
body, Class B speaks to the part of her that wants it — they are
the enemy form of the tracks doc's *partner/operator* source
(gain 7, their imprint, her craving flavoured to *them*), met in
the field instead of hired in town.

**Visual grammar.** The kink's iconography worn in the open —
collar, rope, veil, bell, seal — rendered in the same airbrush
grammar as Solenne (§1 of the art bible: one rendering grammar,
two lightings). A Class B enemy leans Umbra-register the deeper
her path: black-plum and violet shadow over the warm base, and
teal-cyan glow rationed to exactly one element — the organ of
her hypnosis, if she has one (eyes, throat, a held seal). The
grade is state, not decoration (art bible §2): a Class B enemy
met early reads warm; her deep-tier form reads moonlit.

**Mechanical identity.** Voice and aura channels, plus the
kink's own contact act. Their signature move is **demonstration**:
a Class B enemy performs her path's act — on herself, on an
ally, on the field — and the performance feeds Solenne's
pressure on that track at gain scaled by Solenne's own marks
there (Decision 13: the deeper she already is, the faster it
builds). ~~They bait fixation rather than forcing it: the design
intent is a fight the player can lose to a *want*, visibly
building (Decision 13's telegraph), never to a hidden roll.~~
**Amendment 2026-11-27 03:46 PT:** at low susceptibility they
bait, exactly as struck above; past the reason-erosion
thresholds (contracts §15.9) a demonstration can **overwhelm** —
the want stops asking. The fight is still lost to a *want*,
visibly building, never to a hidden roll: erosion is read from
her ledger in the open, and the threshold crossing is
telegraphed before it fires.

### 2.3 Class C — monsters: the hypnotic and the inhuman

**Fiction.** What lives where the moonwell's light doesn't:
things that were never people, or stopped. The setting's hypnosis
lore (design-hypnosis.md) already names the shape — induction is
a property of places and things as much as of operators — and
Class C is that property with a body. A monster's kink effect is
not seduction and not force; it is *environment*: gaze, spore,
web, rhythm — the dungeon itself leaning on the tracks the way
the tracks doc's enemy-imprint route always said it could ("the
dungeon itself trains her").

**Visual grammar.** Umbra register, full: black-plum bodies,
deep violet shadow, ink. Teal-cyan glow marks the hypno organ
and nothing else (art bible §2's rationing rule) — the glowing
eye, the spore motes, the web's wet threads — so the player
learns to read *where the effect lives* at a glance. MoonDeep
proportions hold even here; these are figures in her world, not
imports from another game's.

**Mechanical identity.** Gaze, aura, and contact channels;
hypnosis as their primary weapon and physical damage as the
secondary. A Class C enemy's hypno kit works on the **trance
layer**: it raises Lust on the lust channel, feeds track
pressure, and — its signature — attacks her **resistance as a
visible, eroding quantity** in the Hachina grammar: repeated
hypno hits crack her guard in stages the UI shows, and a cracked
guard multiplies hypno gain until she rebuilds it (a turn spent,
a Faith spend, or a rest — the rebuild's price is tuning).
**(PROPOSAL: the staged guard-crack is adapted from the studied
Hachina seal grammar; contracts canon has susceptibility-as-gain
(Decision 13) but no discrete guard resource. The crack stages
are a presentation of gain multiplication, and this doc proposes
them as such — no new currency, no resist roll.)** ~~No monster
manufactures agreement: a monster at full effect has a girl at
pressure cap in a trance, and what happens next is still battle,
under battle rules (§1 above).~~ **Amendment 2026-11-27 03:46
PT:** a monster at full effect on a girl whose reason erosion
has crossed the threshold does not stop at a trance at pressure
cap: its channel **overwhelms** her into the triggered kink's
act (contracts §15.9), inside the battle, under the overwhelm
state's rules. What it never manufactures is *agreement*: no
signing, no clause, no consent — the act is her own hidden
desire outvoting her reason, which is the ruling's reading
(§15.9, flagged there as Pax's reconciliation).

---

## 3. The roster

Fifteen entries: three per ruled track, one per class wherever
the track allows. Each entry states its **kink-trigger kit** in
the same fields: *pressure* (which track, fed how), *marks* (the
imprint it leaves), *channel* (gaze / voice / aura / contact),
*fixation bait* (how it plays toward the cap, and its arena
interaction), and *on failure* (what the player's failure pays —
for Breeding, the ruled blessing; elsewhere, the canon
consequence named in §1).

### 3.1 Dairy — the hucow route (contracts §14; arena: battle)

**D1. The Milking Hand** — Class A. A dairy-hand built like the
work: forearms, patience, no malice the fiction bothers to hide.
*Presentation:* rolled sleeves, milk-pail at the hip, hands the
portrait keeps finding. *Kit:* **contact** — grapples that become
milkings: each landed grapple raises Lust and feeds Dairy
pressure proportional to what the grapple takes (Decision 15 —
the feed reads the output, as §14.3 rules for her own milking).
*Marks:* Dairy imprint; harvested, his variant makes her craving
arrive flavoured to the pail and the shed. *Fixation bait:* he
does not rush the cap; he keeps her held at high pressure where
the forced-need state (§14.3) is one turn away, and lets the
party's own healing needs tempt the player into letting him
work. *On failure:* a fight lost or won-while-tranced leaves
the full enemy-rate imprint (§1) — the shed's tuition.

**D2. Sister Cream** — Class B, the Dairy embodiment: a hucow
who went all the way and now keeps the shed like a chapel.
*Presentation:* bell at her throat, apron over very little,
the track's presentation stages (§4.1) at their deep step worn
as vestments. *Kit:* **aura + voice** — her field is a milking
rhythm the whole room keeps: while she stands, every Dairy
pressure gain in the fight is amplified (gain cross-talk in
Decision 16's shape, sourced from a person), and her sung
counts land on the §14.4 rhythm's beats, so a forced-need state
running under her aura completes *slower* for the player's
presses — she is conducting. *Marks:* Dairy imprint, partner-
flavoured. *Fixation bait:* demonstration — she milks herself
mid-fight, unhurried, and the demonstration feeds Solenne's
Dairy pressure at gain scaled by Solenne's Dairy marks.
*On failure:* none beyond §1's imprint law; her danger is the
tempo, not a trick.

**D3. The Sump Cow** — Class C. A dungeon beast that found the
deep cisterns and changed: blind, enormous, patient, its udder
grown to glow-flecked sacs that drip light into black water.
*Presentation:* black-plum bulk in violet shadow; the teal is
in the drips and the sacs' seams — the organ is the milk.
*Kit:* **aura + contact** — its field is humidity and smell:
Dairy pressure gain for everyone in the room, every turn,
whether it acts or not; its contact is a nuzzle-shove that
triggers the §13.3 paired-threshold susceptibility (sensation
hits that cost a turn to trance) on a girl whose Dairy
embodiment has raised her sensitivity. *Marks:* Dairy imprint,
flavoured to the cistern — the craving arrives wet and cold.
*Fixation bait:* it never baits; it *waits*, and the room does
the work — the purest form of this doc's Class C doctrine.
*On failure:* §1 imprint law.

### 3.2 Slave — overpowered, kept (contracts §15.2; arena: table/town — battle loads, never fires, Decision 17)

**S1. The Householder** — Class A. A patron of the Table chapter
met on the road: a man whose household runs on orders and who
reads Solenne's posture the way other men read weather.
*Presentation:* steward's coat, keys at his belt, a voice the
text renders low and unhurried. *Kit:* **voice + contact** —
in battle he *commands*: his order-acts load Slave pressure
(§12.4 enemy sourcing) and his grapples are holds that present
the `yield-covenant` choice (§9) at its sharpest — yield and
convert, or pay the damage. *Marks:* Slave imprint. *Fixation
bait:* none in battle, by law — he is content to load the
pressure to cap and let Decision 14 do the rest: the waiting
fires at the table, in his house's grammar, on her return.
*On failure:* pressure carried home is the failure; the fight
itself pays only the imprint.

**S2. The Keeper** — Class B, the Slave embodiment: a mistress
of a great house, kept herself once, now the keeper. Slutty as
livery — the house's colours worn as a gown cut to advertise
what service under her looks like at its deepest tier.
*Presentation:* collar of office, ass-forward portrait grammar
per the track's own presentation stages (§4.2), gold gone to
silver-and-teal at the deep step. *Kit:* **voice + contact** —
her overpower grapples mirror the yield-covenant from the other
side: a yielded grapple against her converts damage to Lust at
partner rate (7) instead of enemy rate — she is *fair*, and the
fairness is the bait. Her commands load Slave pressure with the
§16.6 shape: she is a live wanting-state in the room.
*Marks:* Slave imprint, partner-flavoured — the craving arrives
flavoured to her household until cleansed. *Fixation bait:*
demonstration by proxy — she orders her own servant in
Solenne's sight, beautifully, and the demonstration feeds
pressure at gain scaled by Solenne's Slave marks. *On
failure:* §1 imprint law; and a declined harvest-negotiation
with her costs nothing (§16.4's law, mirrored).

**S3. The Bridle Wraith** — Class C. A thing of the World
chapter's roads: a riderless shape of straps and a bit, wearing
a voice it collected. *Presentation:* black-plum straps hanging
in a woman's outline, no face; the teal is in the bit's ring,
which rings — faintly — when it speaks. *Kit:* **voice (hypno
channel)** — it issues orders in a voice assembled from people
Solenne has obeyed, and each obeyed-or-resisted order feeds
Slave pressure at gain multiplied by her current guard-crack
(§2.3's proposal). It cannot grapple; it can only be obeyed or
endured. *Overwhelm:* at deep Slave reason erosion, a
collected-voice order past the threshold compels an immediate
obedience response — kneel, halt, take the bit — even in
battle: her reason hears the order and her wanting answers
first. This is overwhelm, not the waiting: the Slave fixation
itself still fires at the table (Decision 17, with the
amendment note at contracts §15.6). Each compelled obedience
feeds Slave need back — the voice becomes a craving. *Marks:* Slave imprint, flavoured to the road — the
craving arrives at crossroads and milestones. *Fixation bait:*
it baits the *table*, not the fight: it follows at a distance,
ringing, loading pressure across an expedition so the waiting
is waiting for her at home. *On failure:* §1 imprint law.

### 3.3 Brainwashed — the emptied girl (contracts §15.3; arenas: battle + table)

**B1. The Mesmerist** — Class A. The operator as enemy: the
town mesmerist's dark mirror, a man with a pendulum, a music
box, and a professional's calm. (Canon already names his class:
design-hypnosis.md's mesmerist-class enemies attack on the lust
channel *and* imprint.) *Presentation:* waistcoat, watch-chain
worked to a pendulum, eyes the portrait lights like lamps.
*Kit:* **gaze (beam channel)** — his pendulum-work is the
Hachina beam in MoonDeep dress: sustained gaze attacks that
raise Lust, feed Brainwashed pressure, and crack her guard in
visible stages (§2.3 proposal); at full crack his hypno gain
multiplies until she spends the rebuild. *Overwhelm:* when the
guard stands fully cracked and her Brainwashed reason erosion
has crossed the embodiment threshold, the pendulum stops
feeding pressure and starts spending her: she is overwhelmed
into the offering — fixated self-use, and at deep tiers begging
— despite herself, and completing it feeds Brainwashed need
back, so the next pendulum swing starts closer to the edge. *Marks:* the strongest
Brainwashed imprint in the early game — his harvested variant
installs *his* trigger word until cleansed (tracks doc §4.6:
bound triggers are track-shaped). *Fixation bait:* he baits
the offering (§15.3) — pressure at cap in battle fires fixated
self-use and, at deep tiers, begging that can land on *his*
morale: the one fixation that can do accidental work cuts both
ways, and he is armoured in morale for exactly this reason
(tuning). *On failure:* §1 imprint law, at its most expensive —
his trigger variant is a church-tier cleansing.

**B2. The Soprano** — Class B, the Brainwashed embodiment: a
singer who let the song finish her, and now sings in the
moonwell's choir that may not exist. Slutty as liturgy: a
choir robe re-cut by the Umbra register's loosened hand.
*Presentation:* throat bared, a teal thread of glow along the
vocal line when she sings — the organ is the voice. *Kit:*
**voice (wave channel)** — song attacks that feed Brainwashed
pressure to the whole party's side of the field but land on
Solenne at gain scaled by her Brainwashed marks; her sustained
note is a hold-and-release duel with §15.3's resolution grammar:
while she holds a note, Solenne's pressure climbs; the player
breaks it on the release marker or pays the climb. *Overwhelm:*
at deep Brainwashed marks, a release marker missed while her
reason erosion stands past the threshold does not free her —
she completes the song's answer instead: the offering, held to
the note's end, her deciding drowned in the held tone. The
completion feeds the craving; hymns become a trigger she
carries. *Marks:*
Brainwashed imprint flavoured to music — the craving arrives
with hymns. *Fixation bait:* demonstration — she empties
herself on a held note mid-fight, blissfully, and the room
watches Solenne watch her. *On failure:* §1 imprint law.

**B3. The Moth-Eye** — Class C, a monster *line* (see §5):
lesser, matriarch, and the Seal-Eater of the deep chapters.
A moth the size of a hound, then of a horse, then of a rumour:
wings of black-plum dust, and eyes — plural, arranged — that
glow teal and do not blink in sequence. *Kit:* **gaze (aura +
beam)** — its gaze is a field, not a ray: facing it feeds
Brainwashed pressure every turn; its focused stare is the beam
form, cracking guard. Its defining property is in §5: **its
hypno gain scales with Solenne's existing Brainwashed marks
and conditioning tier** — corruption makes her more susceptible:
~~as gain, never as chance (Decision 13)~~ **amended 2026-11-27
03:46 PT** — gain first, and past the Brainwashed tier
thresholds, reason erosion, until the gaze can **overwhelm**
her into the offering (contracts §15.9). Still never as
chance: the crossing is read off her ledger, deterministically. *Marks:* Brainwashed
imprint flavoured to dust and lamplight. *Fixation bait:* the
offering, again — it wants her at cap, facing it, and its whole
kit is a patience engine for exactly that configuration.
*On failure:* §1 imprint law.

### 3.4 Bondage — the held girl (contracts §15.7; arena: wherever she is bound — battle, positional)

**N1. The Rope Monk** — Class A. A fallen brother of a rope
order: the Hachina census's monk-binders in MoonDeep dress.
*Presentation:* habit cut for work, coils at the waist in
liturgical order, hands inked with knot diagrams. *Kit:*
**contact** — thrown and placed ties: his bind attacks are
scripted sequences in the Hachina pattern (a named tie, laid in
order, escapable by the §15.7 knot sequence worked in reverse —
check, ease, hold, release). A landed tie makes her an anchor
*of his choosing*: the Anchorhold's positional fact with the
ground picked by the enemy. *Marks:* Bondage imprint.
*Fixation bait:* precise and cruel — he binds her at high
pressure and waits: if her pressure is at cap, the holding
(§15.7) fires inside his tie, on his ground, and the party
fights around the fixed point he planted. *On failure:* §1
imprint law; a tie never consents her to anything (§15.7's
standing note) — it takes her movement, not her agreement.

**N2. Madame Cinch** — Class B, the Bondage embodiment: a
rope artist of the parlour circuit, famous, expensive, and
worn like her own advertisement — corsetry as heraldry, rope
as jewellery. *Presentation:* the track's presentation stages
at the deep step; silver-and-teal cord at her wrists that she
is never without and never bound by, quite. *Kit:* **contact +
voice** — display ties: she binds *her own* allies mid-fight
as demonstration, and each display feeds Solenne's Bondage
pressure at gain scaled by her Bondage marks; her called
commentary (the patter of the act) is a voice channel that
raises Lust on the lust channel. When she binds Solenne
directly it is the N1 kit at partner rate — artistry instead
of ambush. *Marks:* Bondage imprint, partner-flavoured.
*Fixation bait:* she baits the vigil: an offered tie, fairly
priced in the open (P3), whose endurance axes (§15.7) the
player will want — and whose holding, once taken at cap, is
the fixation wearing a booking. *On failure:* §1 imprint law.

**N3. The Prison Web** — Class C. Not a spider: a *place* that
hunts — a web grown across a dungeon throat, with the thing
that tends it folded into its centre like a knot that thinks.
(The Hachina census's prison-web bind, as a MoonDeep habitat.)
*Presentation:* wet black threads in violet shadow; teal in
the dew on the strands — the organ is the web itself, and it
glows where it is touched. *Kit:* **aura + contact** — the
room is the attack: movement through its chamber feeds Bondage
pressure per crossing (the web reads as terrain, priced in the
open), and contact with the strands is a bind that tightens on
the §15.7 sequence's beats — struggle out of order and it
holds; work the knots in order and it lets go, having fed.
*Marks:* Bondage imprint flavoured to stillness and dew.
*Fixation bait:* it is a fixation habitat: a girl at cap in
its chamber takes the holding among its strands, and the web
simply keeps the ground she chose by craving. *On failure:*
§1 imprint law.

### 3.5 Breeding — the vessel (contracts §15.8; arena: battle — the table presents and writes nothing)

**R1. The Stud** — Class A. The track's definition with a face:
a rutting brute of the field, bred by some valley's custom for
exactly this, who comes for her the way §15.8 says they all do —
the craving itself draws them, and he is the drawing answered.
*Presentation:* mass and heat, Solenne-register warmth gone to
sweat and brass; the portrait gives him the dignity of an
animal that knows its work. *Kit:* **contact** — he is the
finisher class in its pure form: his turns are spent reaching
her (through the party, at cost to himself — the taunt §15.8
names), his grapples stage the receive, and his finishing in
her — hers by election (the receive action), hers by fixation
(the presenting), or suffered under ordinary battle rules —
writes the conception and pays him the blessing: **healed
whole, might and ward raised, fear and charm burned off, for
the remainder of the fight** (§15.8, ruled). *Marks:* Breeding
imprint is the conception itself; the ledger writes what the
act was. *Fixation bait:* he baits the presenting by *being
nearest* — at cap she presents to the nearest enemy, and his
whole kit is a discipline of nearness. *On failure:* the
blessing is the failure price and it is already paid in the
act; a failed quickening intervention later pays it again at
gestation scale, to his whole party (§15.8, ruled; §4 below).

**R2. The Broodmother** — Class B, the Breeding embodiment:
a woman the fertility office's shadow side produced — a
vessel who manifested, kept manifesting, and now *farms* the
quickening. Slutty as a harvest festival: gravid light-effects
worn as jewellery (the nephilim boundary holds — what she
carries is light, never a body; her silhouette carries the
womb-sigil's glow, §15.8's gestation-as-light, as ornament).
*Presentation:* the sigil-glow at her belly is her one teal —
rationed, and legible: the organ is the vessel. *Kit:*
**aura + voice** — her aura is fecundity as weather: Breeding
pressure gain rises for Solenne while she stands, and Class A
allies' preference for Solenne sharpens (the taunt, amplified);
her voice is the rite's grammar spoken early — she *names the
charges in order* (§15.8's rite sequence) as a taunt-attack,
and each correctly-named charge feeds pressure proportional
to the gestation's actual charge (Decision 15 — the feed
reads the output, and the output here is her own ledger read
aloud). *Marks:* Breeding imprint via her aura's acts, as the
ledger rules them hers-by-source (§12.4). *Fixation bait:*
she baits the presenting by stage-managing nearness — she
positions her studs. *On failure:* §1 imprint law; and she is
the enemy most likely to be standing in the enemy party when
a failed intervention blesses it (§4).

**R3. The Spore King** — Class C. A fungal sovereign of the
Body chapter's deep places (the Hachina census's spore-king
bind, enthroned): a vast crowned sporophore whose court is a
breathing cloud. *Presentation:* black-plum gills, violet
shadow, teal in the spore motes — rationed to the cloud's
edge-lit dust, the organ is the air. *Kit:* **aura (hypno
channel)** — its spores are a two-track weather: Breeding
pressure (the cloud is a pheromone argument) and Brainwashed
pressure (the cloud is also a lullaby), each fed at gain
scaled by her marks on that track, cross-talk by gain only
(Decision 16 — the stocks never mix; the *air* argues two
cases at once). Its bind is the Hachina form: spore-cords that
hold a girl in the cloud while the cloud works. *Overwhelm:*
the two-track weather erodes reason on Breeding and
Brainwashed separately (the stocks never mix, Decision 16 —
and neither does the erosion): whichever track's erosion
crosses its threshold first overwhelms her into that track's
act — the presenting, or the offering — while the cloud holds
her, and the act feeds that track's need back. *Marks:*
imprints on both tracks, flavoured to the deep places.
*Fixation bait:* it baits whichever cap comes first — the
offering or the presenting — and holds her in the weather
for it. *On failure:* §1 imprint law, twice-written.

### 3.6 Shelf tracks — proposals only

The shelf (Oral, Exhibition, Feet — tracks doc §4.7, contracts
§15.4) has no ruled dynamics, so it has no ruled enemies.
**PROPOSAL:** when a shelf track is admitted (hidden-desire
line first, §15.4's test), its enemy trio authors against this
doc's roster shape — one class per entry where the track
allows, kit stated in §3's fields. Named candidates, one line
each, as flavour awaiting admission: ~~*the Gag-Reeve* (Class A,
Oral — a toll-keeper of the mountain passes whose toll is
taken in service)~~, ~~*the Lantern Dancer* (Class B, Exhibition —
she performs; the room's watching is the attack)~~, ~~*the
Cobbler's Saint* (Class C, Feet — a shrine-thing of the road
that blesses travellers' feet and keeps the blessing's price)~~.
None of these writes marks, feeds pressure, or fires anything
until its track exists.

**Amendment 2026-11-27 03:50 PT (Owner ruling).** The shelf
this section waited on no longer exists. **Feet is rejected
entirely** — the Cobbler's Saint is struck with it: no enemy,
no flavour, nothing. **Oral and Exhibition are not tracks**
but longitudinal sensitivities (contracts §17), and a
sensitivity has no enemy trio — it is a property of her body,
not a path an enemy can be rostered against. Enemies whose
kits work a sensitivity's domain (a gagging captor under
§17.7, a hum-spell enchanter under §17.10) feed that
dimension's growth as exposure, under §17's rules, when such
enemies are authored on their own merits; none is authored by
this note. The Gag-Reeve and the Lantern Dancer are struck as
track-enemy proposals; their flavours may be re-proposed as
ordinary enemies, not as a shelf trio.

---

## 4. Counterplay and limits — the ruled lines

The player's defences, all already canon, stated as the
bestiary's limits:

- **Purification does not vent need** (§14.6, generalized at
  §15.1): rites burn marks, lower the track's level, and so
  slow accrual and lower susceptibility *going forward*.
  Pressure already in the body is vented only by the path's
  act, or decays slowly at rest. No enemy in this doc may be
  authored to make purification do more — and none may punish
  purifying beyond §13.4's own price (Faith spent is power
  unbacked).
- **Purification does not decondition** (§16.10): rites act on
  Solenne's ledger. Enemy imprints are cleansed at church-tier
  prices (tracks doc §2) — that is the imprint's own rule, a
  town service on *her* harvested residue — but no rite reaches
  another person's wanting, and no enemy effect in this doc is
  a "conditioning" of a party member: **enemies do not condition
  the party. Umbra does (§16), and she is not an enemy.**
- **Equity decays conditioning** (§16.10) — Umbra's work, not
  the bestiary's; it is listed here because the two pressures
  meet in play: an enemy-heavy expedition is also a cycle in
  which boons go undistributed, and the player defends both
  fronts with the same fairness. Enemy design must not be used
  to tax equity beyond §16.6's ruled costs.
- **Winning untranced denies the full imprint** (tracks doc
  §2): the enemy rate (10) is paid only for fights won while
  she spent turns tranced/exposed. Discipline in the fight is
  the first cleansing.
- **Triggers are secrets** (tracks doc §4.6): a bound trigger
  an enemy has learned is a remote control for one appetite —
  and an ally who knows it owns the antidote. Enemy knowledge
  of triggers is therefore gated content (see §5, Depth
  chapter), never a default property of a stat block.
- **The Anchorhold is a defence as much as a craving**
  (§15.7): a bound girl cannot be moved, grappled off her
  ground, or interrupted — several kits above (D1's holds,
  R1's nearness discipline) are priced against the fact that
  a player can *choose* the holding before the enemy chooses
  its ground.
- ~~**The refusal line — stated once, for the whole bestiary.**
  Enemy effects in this design raise Lust, feed pressure,
  crack guard, write imprints, and bait fixations. They shape
  pressure and opportunity. They do **not** override refusal,
  manufacture agreement, or stand in for it: consent
  architecture stays outside the ledger (§13.6, §6), fixation
  never consents (§15.1), and an enemy exploiting a live
  fixation acts under ordinary battle rules (§15.3, §15.8).
  The Hachina census's *irresistible* variant is adopted only
  in its lawful form: an irresistible **pressure** attack is
  one whose gain cannot be reduced by guard — it still buys
  nothing but pressure. An effect that compelled an *act* —
  that made her agree, offer, or sign — would cross the line,
  and this doc does not author one. **OWNER DECISION (cross-
  reference):** the party lane is surfacing the cognate
  question for §16.7 — whether Umbra's conditioning of party
  members may reach brainwashed/enslaved endstates (Decision
  18's scope). The enemy-facing analogue is narrower and is
  stated here so the two are not confused: *no enemy effect
  compels an act* is this doc's line, and it stands unless the
  Owner rules otherwise in that other conversation; nothing in
  the roster above depends on the answer.~~ **STRUCK 2026-11-27
  03:46 PT by Owner ruling** ("enemy actions can and do trigger
  such an overwhelming, addicting overpowering solenne abandons
  reason more as she becomes more susceptible, revealing her
  increasingly progressing kink(s) corruption"; daily log
  ~/memory/2026-11-27.md, 03:46 PT entry). **The line as amended
  — for Solenne only:** enemy effects raise Lust, feed
  pressure, crack guard, write imprints, and bait fixations;
  and as her marks and conditioning tiers accumulate, they
  also **erode her reason** (contracts §15.9). Past the named
  tier thresholds an enemy effect **can compel the triggered
  kink's act**: she is overwhelmed and acts despite herself,
  and being overwhelmed is **addicting** — the act feeds need
  back, so each overwhelm makes the next easier. The Hachina
  census's *irresistible* variant is now adopted in full for
  her: irresistible gain at low susceptibility, irresistible
  *compulsion* at deep erosion. What still does not move:
  overwhelm signs nothing, agrees to nothing, and grants no
  one a claim — consent architecture for clauses and terms
  stays outside the ledger (§13.6, §6), and **party members
  are outside this amendment entirely**: §16.7's law for them
  stands unamended, and the party doc's §4 question remains
  open on its own terms.

---

## 5. Escalation across the chapters

Chapter order is ruled (§12, Decision 5): **Charter / Battle /
Table / Body / World / Depth.** Enemy kink pressure scales
along it in kind, not just in numbers:

| Chapter | What the bestiary is doing |
|---|---|
| **Charter** | Near-clean. Class A muscle with no kink kits — the game teaches battle before it teaches wanting. The one exception is authored as a warning, not a threat: a single Class B glimpse (Sister Cream at a distance, unaudited by combat) so the player has *seen* an embodiment before one matters. **(PROPOSAL: the glimpse is this doc's staging, not ruled content.)** |
| **Battle** | The kits switch on, one track at a time: D1, B1, N1, R1 in their lesser forms — pressure and Lust, imprints at full rate for the careless, fixation baited but escapable by discipline. The Mesmerist (B1) is the chapter's lesson: guard cracks, visibly, and can be rebuilt. |
| **Table** | The social front: S1 and S2 in their own arena, where Slave pressure loaded in the field comes due (Decision 14/17's round trip made playable). Class B demonstrations move indoors; the harvest brings conditioned proposers (§16.5) and enemy-imprinted clauses (§12.3) to the same table — the chapter where the player learns that battle was only half the war. |
| **Body** | The embodiment chapters' own enemies at full form: D2, D3, N2, N3, R3 — aura enemies and habitat enemies (the Sump Cow's room, the Prison Web's chamber) where pressure is terrain. Paired thresholds (§13.3) start answering back: her own embodiments raise her susceptibility, and these enemies are authored to be the hits that notice. |
| **World** | Mixtures and hunters: Class B embodiments travel in pairs across tracks (gain cross-talk, Decision 16, becomes an enemy tactic — one fixation live makes every other kit faster); the Bridle Wraith (S3) works the roads between places; enemies begin to *prefer* her openly (§15.8's taunt, generalized as behaviour — **PROPOSAL** beyond Breeding). |
| **Depth** | The hypnotic deep end: B3's line completes, mesmerist-class enemies carry bound triggers (§4.6) and spend them, and hypno kits arrive with the guard-crack at its most developed. What the Depth tiers did to her susceptibility (design-hypnosis.md §2: each tier raises her lust-gain multiplier from trance/hypno-class attacks, and widens what counts as an inducer) is cashed here — the chapter is priced for the girl who chose to go deep. |

**Reason-erosion thresholds across the chapters (amendment
2026-11-27 03:46 PT).** Structural bands, read per track from
her marks and conditioning tier (contracts §15.9); the numeric
cutoffs are tuning — the tuning spec owns gain (its T-14) and
the erosion cutoffs join it as proposals when ratified; no
second numeric system is authored here:

- **Guarded** — below the track's embodiment threshold:
  enemy effects move pressure only. No overwhelm.
- **Cracked** — embodiment threshold crossed, or the guard
  fully cracked: erosion is visible on the track's readout;
  overwhelm only at pressure cap, under a matching trigger.
- **Addicted** — deep tier (the tier-3 shape): overwhelm at
  high pressure; each overwhelm feeds need back, shortening
  the runway to the next.
- **Overpowered** — the deepest tier (tier 4+, Blank where
  the track names it), or a bound trigger spent: overwhelm
  at moderate pressure; a spent trigger fires its track's
  act directly.

The chapters cash the ladder in order: Charter fights a
Guarded girl; Battle teaches Cracked; Body's embodiments put
her at Addicted on the tracks she has fed; World hunts the
girl the ladder describes; Depth is priced for Overpowered.

**The Moth-Eye line — the deepening monster.** One line,
three forms, escalating by ~~a single ruled principle:
*susceptibility is gain* (Decision 13)~~ **two coupled ruled
quantities (amendment 2026-11-27 03:46 PT): susceptibility is
gain *and* reason erosion (Decision 13 as amended; contracts
§15.9).**

- **Lesser Moth-Eye** (Battle): gaze aura at base gain. A
  tutorial in facing: turn away, break the field, or pay
  pressure at the printed rate.
- **Moth-Eye Matriarch** (World): the same kit, but her gain
  now reads Solenne: pressure gain from her gaze is multiplied
  by a factor that grows with Solenne's **Brainwashed
  conditioning tier** — the marks she already carries are the
  lens the gaze focuses through. A girl with no Brainwashed
  history meets a moth; a girl deep in the track meets a
  mirror.
- **The Seal-Eater** (Depth): the line's end — a Moth-Eye that
  has learned to eat the guard itself: its beam cracks guard
  at double rate, its aura gain scales with her Brainwashed
  marks *and* her Depth tier (design-hypnosis.md's amplifier,
  arriving as an enemy), and it carries one **bound trigger**
  if the campaign has leaked one (tracks doc §4.6) — the only
  enemy in the bestiary authored to spend a trigger, gated
  behind the leak, never by default. At Overpowered erosion
  the spent trigger does not merely feed pressure: it
  **overwhelms** her into the trigger's act, and the act
  feeds Brainwashed need back — the Seal-Eater is the
  craving loop with a face.

The line's lesson is the game's thesis in one stat block: the
monster does not get stronger down the chapters. *She gets
more susceptible* — by her own ledger, at the gain rate she
chose, visibly, with the counterplay (purify the marks down,
cleanse the imprint, keep the guard rebuilt) priced in the
open at every step — **and, past the thresholds, her reason
thins with it (amendment 2026-11-27 03:46 PT): the reveal the
chapters are priced to show is a girl whose wanting
increasingly outvotes her deciding, legibly, before it
happens.**

---

## 6. What this doc does not do

- It authors no numbers. Every magnitude named above — gains,
  crack rates, amplification factors, the Seal-Eater's
  multipliers — is tuning, fixed when content is authored
  under the registry discipline of §4 (contracts §15.5, §16.8
  carry the same rule).
- It creates no clause records, no tracks, and no party-member
  mechanics; Decision 2 (clause subjects are Solenne only)
  stands untouched, and §16's conditioning remains Umbra's
  alone.
- It takes nothing from the studied reference but grammar:
  channels, scripted per-enemy sequences, eroding resistance.
  No Hachina names, text, characters, or assets appear above;
  the census in the head of this doc is the whole of the debt.

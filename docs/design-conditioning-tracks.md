# Conditioning Tracks — Design Expansion for MoonDeep

**Status:** Design proposal by the studio, 2026-10-26, written to the studio's direction
of the same day: the game gets a different name, and the hypnosis design gains
erotic, kink-specific **long-term conditioning tracks** — what she repeatedly
does to herself in subspace, and what others do to her, permanently reshapes
what she craves, how her body presents, and which endings she can reach.
Extends the design-basis notes (Battle-Lust) and docs/design-hypnosis.md (Depth) without
contradicting either. All values are ours to tune; all characters are adults.
Behavior/concept level only — no source-game assets, text, art, or code.

**Studio narrative rule (binding, from the NTRanch progression model):**
conditioning never installs a foreign desire. Each track surfaces a desire
the heroine already has hidden, or dissolves the block keeping her from it.
Her internal voice renders this: early on she is aroused and enjoying herself
but embarrassed and hesitant inwardly, and that hesitation is what shows
outwardly; as conditioning deepens she becomes more eager and outwardly
embracing — because the wanting was always hers. Every track spec below
names, per heroine, *which hidden desire it taps or which block it dissolves*.
That line is not flavor; it is the consent-legibility device the whole
progression runs on.

---

## 1. The rename

The game no longer carries the source game's name. The internal
reference notes keep the source game's name, *Jessika's Curse* —
that is the reference work. Ours is ours.

Candidates, with a search-index collision check (2026-10-26; indicative only,
not a trademark clearance):

| Candidate | Collision check | Verdict |
|---|---|---|
| *The Deepening* | Taken — a Steam game/book series already uses it (*The Deepening: Eco-Offensive*) | Reject as a bare title |
| *Trancebound* | Minor uses only (a remix project, an AI roleplay listing); no game of note | Viable |
| *The Moonwell Deepening* | No game surfaced under this name | Rejected by the studio, 2026-10-26; title ruled **MoonDeep** |
| *Succumb* | Very generic; drowns in search | Reject |
| *Pendulum* | Generic; many products | Reject as a bare title |

**RULED (the studio, 2026-10-26): *MoonDeep*.** The studio rejected *The
Moonwell Deepening* and, after a second pass over English and Japanese
candidates, ruled **MoonDeep** (studio's styling) — the moonwell as a
place she sinks into, one word, no collision surfaced. The doc uses
**MoonDeep** as the title from here; "moonwell" survives only as the
in-world name of an induction site.

**Heroine rename — RULED (the studio, 2026-10-26).** The lead is **Odette**,
a proud knight — and her cursed alter ego is **Odile** (single-l,
the ballet spelling — an initial double-l
"Odille" was corrected to this, 2026-10-26). The white-swan/black-swan pairing is public-domain
ballet, and it maps the design exactly: Odette commands, Odile
craves, and the game is the negotiation between them. The three earlier
design forks translate unchanged (Jessy → Odile throughout:
Odile-initiated choices remain vetoable at a lust cost). Celeste /
Noctis was the studio's other liked pair and is recorded as the
runner-up; it was not adopted (Noctis carries a strong Final Fantasy
XV association).

---

## 2. The model: three clocks, one amplifier

| Axis | Clock | Raised by | Relieved by |
|---|---|---|---|
| **Lust** (Battle-Lust, the design basis §3) | Per expedition, 0–100, never decays in the field | Enemy lust-channel attacks | Town services only |
| **Depth** (the hypnosis design §2) | Campaign, ratchet, tiers 1–5 | Deliberate trance sessions at induction sites; harvested imprints | One quest, once, one tier (the Unraveling) |
| **Conditioning** (new, per track) | Campaign, per-track 0–100, tiered 0–5 | Repeated acts on that track — hers, a partner's, an enemy's | Per-track cleansing (town service, priced, partial) |
| **Craving** (new, per track) | Days-scale pressure | An installed track going unmet | Satisfying the track (session, service, or event) |
| **Temptation** (new, denial only) | Campaign while the vow holds | Lust attacks, unmet cravings, trance exposure, time | The vow breaking — or being kept to a milestone (§5) |

**Depth is the amplifier.** Conditioning gain from any source is multiplied
by `(1 + 0.25 × Depth tier)`: hypnosis doesn't choose what she becomes, it
makes whatever she *does* stick faster. Depth also gates *self-induction*:
at Depth 2+ she can enter subspace at camp or in town without a site or an
operator — which is what makes self-conditioning a full playstyle rather
than a tutorial verb.

**Subspace is the room where tracks grow.** Entering subspace — at an
induction site, via the combat Trance stance, or by self-induction — puts
her in the state where conditioning registers:

- Resistance drops: conditioning gain ×1.5 while in subspace, from any
  source, hers included.
- Self-play actions unlock (§3 tracks): the focused, repeated acts that
  build each track. Outside subspace the same acts are unavailable or
  cosmetic — the trance is what makes them *training*.
- Time passes in intervals. An enemy interruption in the field is a real
  risk: she starts any fight entered from subspace at elevated Lust.
- Odile is present. In subspace the internal voice is Odile's, which is how
  the player *hears* the studio rule: early sessions are embarrassment and
  negotiation; deep sessions are Odile asking, then Odette agreeing.

**Three sources, three prices.** Every track grows from the same act
performed three ways, and the differences are the game's social geometry:

| Source | Gain/interval | Cost | Residue |
|---|---|---|---|
| **Self** (she does it, player directs) | 4 | Time; raises her own craving honestly | None — clean progress, her choice throughout |
| **Partner / operator** (an NPC conditions her: the mesmerist, a dairy hand, a dominant householder, a lover) | 7 | Gold or favors; requires the relationship | Their *imprint*: +Depth tuition per the hypnosis design, and her craving arrives flavored to *them* until cleansed |
| **Enemy imprint** (suffered in combat: overpowering grapples, mesmerist attacks, track-specific lust moves) | 10 if the fight is won while she spent turns tranced/exposed | The fight itself; she doesn't choose the flavor | Their trigger variant until cleansed at church-tier prices (as the hypnosis design §2) |

Self-conditioning is the slowest and the only residue-free route — the
build for a player who wants her to *choose* this. Partner routes are the
economy route. Enemy imprinting is the roguelike route: the dungeon itself
trains her, and winning decides whether it was tuition or damage.

---

## 3. Sessions and the benefit engine

A **session** is one subspace visit spent on one track focus, measured in
**intervals** (abstract units; ~a scene beat each). The player picks the
track and the length up front, and can extend at the door of each interval
with the craving cost of stopping *shown* — the game's core temptation UI.

**Conditioning per interval:** base gain by source (table above) ×
subspace multiplier × Depth multiplier. Crossing 20/40/60/80/100 raises the
track tier 1–5. Tier effects per track are specified in §4.

**Benefit rolls (the studio's mechanic):** every interval rolls on the
track's benefit table. The longer she goes, the better it pays *and* the
deeper it sets — one dial, two directions:

- **Gold.** Each track has an in-world income flavor (§4): milk sold,
  service wages, gifts and tribute, performance fees. Roll 55%: gold =
  track base × (1 + tier), jittered by the run's seeded RNG.
- **Stat glimpse.** Roll 12% + 1% per interval already spent in this
  session: a temporary +1 to the track's paired stat until next rest.
  At a tier crossing, one pending glimpse becomes **permanent** — this is
  how long sessions convert to character growth, and it is deliberately
  the same roll, so the player feels the gamble become a guarantee at
  exactly the moment the conditioning sets.
- **Skill spark.** Roll 5% + 1% per interval beyond the third: she learns
  one skill from the track's skill list (seeded draw, no duplicates;
  when the list empties, sparks convert to a permanent stat +1). Skills
  are real loadout skills under the design basis's limited-equip rule, so a
  conditioned body is a *build*, not just a state.

Determinism note: all rolls draw from the run's seeded RNG stream at a
defined tick point, exactly as the design basis's disobedience roll — sessions
are replayable and testable, never wall-clock random.

**Craving, the maintenance economy.** At tier 1+ a track installs a craving
with a period: `days = max(1, 6 − tier)`. While unmet, craving does three
things, in escalating order: her internal-voice lines for that track start
appearing in town; her Lust gain multiplier in combat rises +10% per unmet
track; and at double-period overdue, that track's acts enter her
**disobedience table** — in Battle-Lust's upper band, a replaced command
can now be *the craving's act* (she milks herself mid-fight, kneels,
presents — per track, §4). Craving is never a stat tax; per the design basis's
founding choice, the cost is agency. Satisfying a craving (a session, a
partner visit, a town service) resets the period and pays the session's
benefit rolls as normal — the loop is generous on purpose: this is a game
about a girl whose needs have become her economy.

**Body and presentation changes.** Each track carries presentation stages
tied to tiers — sprite/portrait state variants, outfit unlocks, expression
sets. Art-budget discipline: stages are capped at **3 visual steps per
track** (early / set / deep), however many mechanical tiers exist, so the
matrix stays shippable.


---

## 4. The tracks

Each spec: the act, what it installs, tier effects, benefits, the craving's
disobedience act, presentation stages, and the town/NPC surface. Extension
tracks (§4.7) prove the frame is general: any kink that fits *act → craving
→ economy* can be added without new systems.

### 4.1 The Dairy Track — breasts → the hucow (studio-specified)

- **Acts.** In subspace she plays with her breasts — kneading, suckling
  play, pumping toys from the conditioning-lab prop family; partners milk
  or handle her; a milking-machine fixture is the lab's version. Enemy
  source: breast-focused lust attacks and grapples.
- **What it installs.** Sensitivity first, then growth, then production:
  her breasts **enlarge one presentation stage per two tiers** (3 stages),
  she becomes able to **lactate** (tier 2), then to let down **on command
  or trigger** (tier 4). The craving is to *be milked* — fullness is a
  felt state, not a meter abstraction: internal voice, then visible
  discomfort cues, then the disobedience act.
- **Fullness sub-meter.** Once lactating, fullness refills over time and
  after arousal; milking empties it. Overfull = Lust gain +, distraction
  lines; milked recently = the Afterglow buff (party morale, §4.3 shares
  the buff machinery). Milk is an inventory good: sold raw, or crafted
  ("moonmilk" potions — a lust-relief consumable that is *not* a town
  service, the track literally produces its own sink; using her own
  product to manage Battle-Lust is the track's signature loop).
- **Benefits.** Gold: milk sales at the dairy barn, price scales with tier
  and stage (she becomes a *prize* producer). Paired stat: VIT (body) /
  CHA (pride in it). Skills: **Letdown** (distraction / ingredient burst),
  **Gentle Hands** (milk another — party support: clears one ally's
  craving), **Barn Rights** (passive daily milk income without a session).
- **Disobedience act.** Kneading herself; at deep tiers, hiking her top
  and offering — to the nearest hands, ally or enemy.
- **Town surface.** The dairy barn (new operator: the Dairykeeper — buyer,
  milking service, partner-conditioning source), fitted bras/cup-size shop
  beats that mark the growth stages in dialogue, a milking-parlor service
  that satisfies the craving without a self-session.
- **Ending flags.** *The Prized Cow* (she is kept, cherished, and owned by
  the barn) vs *The Dairykeeper's Partner* (agency flip: the barn is hers;
  she keeps books nobody expected a hucow to keep).

### 4.2 The Slave Track — ass → overpowered → the consensual TPE (studio-specified)

**Renamed 2026-11-27 00:48 PT (Owner ruling).** This track
was the **Service** track. The Owner ruled the name **Slave**,
and the reframe that comes with it: what the track always
matured into — total power exchange — is now its stated frame
from the first tier, and the exchange is *consensual* as this
doc uses the word everywhere: a structure she enters by her
own choice, on negotiated terms, and sustains by her
continuing choice. The craving is for the arrangement itself.
Dated entries and quoted words written before this note keep
the old name — they are the record of their moment; this note
carries the mapping. The mechanics the old name carried —
service work, the Yield stance, the Household and Perfect
Service benefits — keep their names: they are what she does
inside the arrangement, not the arrangement's name.

- **Acts.** In subspace she plays with her ass — plugs, training, presenting
  practice; partners spank, plug, and overpower her in training bouts;
  enemy source: grapples she loses, pin/overpower lust finishers, bandit
  and boss "claimed" cinematics survived.
- **What it installs.** A paired craving: **to be overpowered** (the body's
  want) that matures into **to be kept** (the life want): taken in hand by
  someone stronger, put in a collar, given a household and orders in it.
  TPE arrives by degrees — first she craves the moment of being pinned;
  by tier 3 she craves *instructions*; by tier 5 she craves the whole
  arrangement, total power exchange as domestic peace. And the
  exchange is consensual in the strong sense: negotiated terms,
  entered by her choice, sustained by her continuing choice —
  what deepens by tier is how much of her life she has chosen
  to hand over, and the handing-over is itself the craving.
- **The Yield stance (combat verb).** From tier 2: instead of resisting a
  grapple she can **Yield** — damage converts to Lust + imprint gain, and
  a yielded fight she still wins pays out like a partner session. Yielding
  is surrender as a tactic, kin to the Trance stance: the game keeps
  making "letting it happen" a decision with a price and a payout.
- **Domestic economy.** The Slave track is the steadiest gold in the game: inn
  shifts, housekeeping for the manor, serving at the tavern — wages +
  tips, paid per session-equivalent, available whenever she presents
  herself for work at tier 1+. It's deliberately *reliable where the other
  tracks are gambly*: the slave build is the game's econ backbone.
- **Benefits.** Gold: wages (above). Paired stat: DEX (grace under orders)
  / STR (being handled made her strong). Skills: **Household** (cooking
  buffs for the party; equipment upkeep discount), **Perfect Service**
  (party buff when she follows the leader's issued commands three turns
  running), **Present** (taunt-by-offering: draws enemy attention to her,
  on her terms).
- **Disobedience act.** Kneeling. At deep tiers: presenting — bent,
  offered, waiting to be taken or told.
- **Presentation.** Posture softens (sprite idle changes), collar item
  tiers (ribbon → leather → named collar), uniform outfits (maid first —
  the game's iconic look for this track), a kneeling idle in town.
- **Town surface.** The manor householder (partner-conditioning source and
  the TPE relationship's face), the innkeeper (employer), a collarwright.
- **Ending flags.** *Kept* (consensual TPE: domestic slave to the
  householder, ending text frames it as the peace she chose piece
  by piece) vs *Head of
  Household* (agency flip: the house runs on her discipline; the
  householder takes orders about everything except her).

### 4.3 The Brainwashed Track — mind → the emptied girl (Owner-ruled 2026-11-27)

- **Hidden desire — Solenne.** Her discipline is a mind
  that never stops: the vigil kept by *deciding*, minute
  by minute, to keep it — every order weighed, every
  temptation answered by an act of will. Umbra's version
  is the wish underneath the discipline: to stop
  *thinking*. The blankness she already rehearses in
  prayer and drill — the emptied, listening stillness the
  order praises — craved as something *imposed*: a mind
  emptied for her, so the deciding finally stops. It is
  Bondage's root (§4.4) carried inward: the rope holds
  her body still; this holds her thoughts still. And it
  is the shallow water of *The Reprieve* (§4.5) — that
  ending is this track's deep country. (Written
  2026-11-27 under §4.7's rule. This track replaces the
  Doll track by Owner ruling — "brainwashed replaces
  doll" — and contracts §15.3 carries its dynamics under
  the same replacement.)
- **Acts.** In subspace she practices letting go —
  mantra and rosary drills Umbra slows down, edging
  games whose rule is *don't think, just feel*, being
  talked down into trance by a partner's voice; partners
  use her in training (positional coaching, orgasm
  control — the teaching lands because her mind is
  elsewhere); enemy source: mesmerist and trance
  attacks, direct stimulation lust attacks, toys planted
  by trapper enemies, a "demo" exhibition bout where she
  performs emptied for a crowd.
- **What it installs.** The craving to **be emptied** —
  to have the thinking done elsewhere. Progression runs
  receptivity first (suggestion lands faster; a command
  word quiets her mid-thought), then priority (her
  thoughts fill with service, arousal, training, and
  pride in being good at it — per the studio's standing
  ruling on this endpoint: not quiet, not blank from the
  outside; *deciding and knowing* are what she
  surrenders, and her internal voice stays present and
  busy), then depth (she seeks the emptied state the way
  other tracks seek their objects — an unemptied mind at
  high tier reads as noise: she fidgets for a voice, a
  word, an order to think around).
- **Threshold and boon.** At threshold the track's
  orgasm conditioning becomes embodiment: orgasms **on
  command** (tier 3), the refractory period trained away
  (tier 4 — she can be brought off and be ready again at
  once), and the **Cum-Drunk Afterglow** — now read as
  the blank dropping in on command: after an orgasm,
  thought stops and she gains the powerful Afterglow
  state (speed +, party morale) instead of the spent
  state that ends other girls' fights.
- **Investment.** Two axes: **potency** — the
  Afterglow's magnitude and duration, which is to say
  how deep the blank drops; and **readiness** —
  consecutive uses before she is spent (the refractory
  period trained away, deepened by spend). Investment
  raises the ceiling; it never lowers the per-unit
  price (contracts Decision 15).
- **Need.** The need to be emptied. Each use feeds it:
  her own hands answer the moment and teach the mind to
  expect emptying; the pressure is the difference
  between emptying herself and being emptied, and it
  grows in the direction of the craving.
- **Fixation — the offering.** In battle, fired need
  consumes her turn: fixated self-use, and at deep tiers
  begging — the only disobedience act that can target an
  *enemy's* morale instead of wasting her turn, if her
  CHA carries it. At the table, the same state wears its
  dialogue form (below). The offering is this track's
  fixation in both its native arenas; contracts §15.3
  carries the law of it.
- **Dialogue narrowing (the visible mind).** At tiers
  3+, her dialogue options *reorder*: flirt / offer /
  please options surface first, proud-knight options
  sink — never removed, and Umbra-first choices can be
  overridden by the player at a Lust cost (the hypnosis
  design's veto, applied at the sentence level). Under
  this track the reordering reads as what it is: a mind
  reaching for the emptied options first, because
  thinking has become the effort.
- **Resolution.** Orgasm control is this track's
  training grammar, so the player's sequence is a
  **hold-and-release timing** one: hold to build her,
  release on the marker. Each clean release advances her
  toward the orgasm that completes the state; the state
  resolves only by her coming — the act completing.
- **The last gate — Blank.** The track's terminal state
  has a name (Owner amendment, 2026-11-27 01:10 PT). At
  tier 4 and beyond she does not merely stand deep in a
  track: she has reached **Blank** — the emptied state
  as a standing condition, the point past which the
  deciding does not come back on its own between scenes.
  Blank is the gate's name, not a new mechanic: the tier
  numbers are unchanged, and everything this spec and
  contracts §15.3 rule at deep tiers is ruled of a girl
  at Blank. *The Reprieve* (§4.5) is gated through it.
- **Benefits.** Gold: gifts and tribute from admirers
  (unreliable, large — the mirror of Slave's steady
  wages). Paired stat: CHA / LUK. Skills: **On
  Command**, **Again** (ignore one Succumb per
  expedition — readiness trained into her), **Read a
  Partner** (seduction recon: learn an NPC's hidden
  desire or an enemy's track weakness).
- **Disobedience act.** Rubbing against the nearest
  anything; at deep tiers, begging — and at the deepest,
  going quiet mid-sentence, waiting for someone to think
  for her.
- **Presentation.** Expression sets (glazed, heart-eyed,
  tongue-out bliss states from the studio's ruled ahegao
  bar), a permanently softer portrait at deep tiers,
  toy-belt outfit line.
- **Town surface.** The courtesan-trainer at the
  bathhouse (partner source — her method is voice and
  rhythm, and the town knows her as a mesmerist in all
  but name), admirers' gift events, a toy shop that is
  also an intel broker.
- **Ending flags.** *The Emptied* (surrendered pole: a
  keeper's voice does her thinking — she is blissful,
  busy, and chosen-for, her days full of service and
  arousal and nothing she had to decide; it leans toward
  *The Reprieve*'s register without reaching it: she
  still has an owner of one voice, not an owner of her
  life, and the choosing was hers at every gate on the
  way) vs *The Mesmerist* (agency flip: the emptied girl
  learns the voice — the bathhouse's girls go quiet at
  *her* word now; the training that ran her is hers to
  run).

### 4.4 The Bondage Track — rope → the held girl (Owner-admitted 2026-11-27)

- **Hidden desire — Solenne.** The discipline she is proudest
  of is stillness: the vigil kept motionless, the posture held
  past comfort because the rule asks it. Umbra's version is
  simpler — she wants the stillness *imposed*, the rope to do
  the holding so her will can stop performing it and rest
  inside it: restraint she outwardly endures as one more
  discipline and inwardly craves as the one place she is
  allowed to stop deciding. (Written 2026-11-27 under §4.7's
  rule: no track ships for a heroine before her line exists.)
- **Acts.** In subspace she practices on herself — wrist and
  ankle ties, a training harness, breath-and-stillness drills
  against the rope's patience; partners tie her (formal rope
  work, suspension at deep tiers, being left bound as a
  household fixture); a rope-frame fixture is the lab's
  version. Enemy source: binding and net traps, grapples that
  end in restraint, captor scenes survived.
- **What it installs.** The craving to **be held** — not
  touched, not used: *held*. Progression runs sensation first
  (the rope's pressure becomes comfort, then sought), then
  duration (she settles instead of struggling, then asks with
  her posture to be left longer), then surrender of the clock
  (at deep tiers she stops tracking how long; time in rope is
  the track's own country). Fullness' analogue is
  **looseness**: an unbound body at high tier reads as
  unfinished — she fidgets, touches her wrists, dreams of
  knots.
- **Economy.** The track the old shelf note said "pays in
  freedom" — and it does, but freedom has a gold face: keepers
  pay to have her held (a bound vigil kept in a patron's hall,
  a prisoner-display at the parlor), and her escape work is
  hireable (she tests other people's locks, wards, and cells —
  the only track whose income is other people's restraint).
  Deliberately *episodic where Slave's wages are steady*: big
  fees, irregularly, when someone wants a girl who can be
  bound beautifully or a lock proven honestly.
- **Benefits.** Paired stat: VIT (a body trained to endure) /
  DEX (hands that know knots from inside them). Skills:
  **Anchorhold** (the boon as loadout skill — contracts §15.7
  carries its dynamic: rooted, she cannot be moved, knocked
  down, or interrupted while she holds), **Slipknot** (escape
  any mundane restraint, once per expedition — the track's
  signature irony, kept honest by the craving: the girl who
  can always leave is the girl who stays), **Read the Rope**
  (recon: read a restraint, trap, or captor's rigging at a
  glance — its maker's skill and its weakness).
- **Disobedience act.** Touching her wrists together and
  holding them out — offering them. At deep tiers: kneeling
  into the posture of a tie she isn't in, and waiting to be
  made real.
- **Presentation.** Rope-marks as a portrait detail at set
  stage (faint, worn proudly), harness and rope-belt outfit
  line, posture stages (early: she stands straighter, as if
  already held; set: wrists carried together at rest; deep:
  the offered-wrists idle in town).
- **Town surface.** The ropemaker's loft (new operator: the
  Rigger — rope and fittings sold, formal tying as a partner
  service, partner-conditioning source), the parlor's
  prisoner-display (satisfies the craving without a
  self-session), a lock-and-ward shop whose keeper hires her
  escape tests.
- **Ending flags.** *The Held* (kept bound in a keeper's
  house — displayed, cherished, and let out exactly as often
  as the arrangement says; the peace of a girl whose
  stillness is finally someone else's job) vs *The Rigger*
  (agency flip: the loft is hers; nobody in town is tied
  without her hands or her leave, and her own rope hangs by
  her own door, for her own asking).

### 4.5 The Breeding Track — womb → the vessel (Owner-admitted 2026-11-27)

- **Hidden desire — Solenne.** Her order kept the body the
  way it kept the chapel: swept, ordered, and *unused* —
  the vessel polished and never filled, purity as a
  discipline of holding herself in reserve for a purpose
  that never came. Umbra's version is the purpose arriving
  from the wrong direction: she wants the vessel *used* —
  taken in the field by the enemies she was trained to
  destroy, filled by them, and made to carry what they
  leave in her. The monastery's discipline turned entirely
  toward fertility rites: the same body, the same obedience
  to a function, the function inverted. And underneath it
  sits the root she shares with the rope (§4.4): to be bred
  is to stop deciding — the body's purpose decides, and she
  only has to receive it. (Written 2026-11-27 under §4.7's
  rule: no track ships for a heroine before her line
  exists.)
- **Acts.** In subspace she rehearses receptivity — the
  fertility liturgy performed alone as drill, presenting
  practice, belly-pressing and holding what she is given to
  hold in training; partners are the shrine's rite-keepers
  and a lover's deliberate attempts. Enemy source — and
  this track's signature: the enemy source is not residue
  to be cleansed but the *point*. Grapples and lust
  finishers that end with an enemy finishing in her,
  mesmerist sowing attacks: the dungeon does not merely
  train this craving, it is the craving's preferred
  supplier, at the full enemy-imprint rate.
- **What it installs.** The craving to **be filled** — to
  be cum into, by enemies, in the field. Progression runs
  sensation first (fullness as a felt state, kin to the
  Dairy track's), then receptivity (her body presents
  before her mind has agreed — the disobedience act
  arriving early), then gestation: the craving gains an
  object beyond the act itself — not the filling but what
  the filling *starts*.
- **The gestation and the conception count.** Each enemy
  finishing in her is a **conception**, and conceptions are
  this track's ledger: the **conception count**, written
  per gestation. Conceptions charge a **gestation** — an
  ethereal pregnancy, tracked as the **quickening**
  sub-meter: how charged the vessel is, advanced per
  conception (contracts §15.8's vessel-depth investment
  scales the charge). Each conception also **accelerates**
  the gestation — speed, not only charge (Owner ruling,
  walk closure 2026-11-27): the more she is bred, the
  sooner the manifestation comes due. When it comes due
  it demands the quickening rite (contracts §15.8) as an
  intervention under deadline — faster and more complex
  each successive time — performed at the shrine or an
  induction site, on consecrated ground, never mid-battle.
  A failed intervention blesses the **enemy party**
  instead; a manifestation that comes due with its
  appearance requirements unmet, or on unconsecrated
  ground, defers — and the next battle it gestates even
  faster, the deferral compounding.
- **The nephilim — the boundary, stated plainly.** What
  she carries is ethereal and spiritual, and what manifests
  is a **manifestation, not a person**: the nephilim has no
  body, no childhood, no name of kinship, no dialogue of
  its own and no will she must answer to. It appears at the
  rite's completion, it bestows — a blessing, or a lustful
  event (contracts §15.8) — and it is gone. No system in
  this design ages it, raises it, fields it as a party
  member, or gives it a body's needs; her body is never
  depicted changed by a physical pregnancy — the gestation
  shows as light (see Presentation), because what she is
  pregnant with is her own wanting, given a shape bright
  enough to hand something back.
- **Economy.** The track pays in *blessing*, and blessing
  converts to gold at one remove: the shrine's fertility
  office pays rite-fees when the nephilim's blessing is
  bestowed on patrons — fields, marriages, voyages blessed
  at the quickening rite — and enemies who leave her
  blessed drop sanctified spoils that sell at a premium.
  Deliberately the least reliable income in the game: it
  pays in lumps, only when a gestation completes, and the
  party pays the other half of the price in the field,
  fighting the blessed men her craving made (contracts
  §15.8).
- **Benefits.** Paired stat: VIT (the body as vessel) /
  LUK (what the manifestation brings is luck-shaped).
  Skills: **Draw the Eye** (taunt-by-offering, kin to the
  Slave track's Present — enemies come for her, and hers
  is the only taunt that is also the craving),
  **Blessed Ground** (after a conception in a fight, the
  ground she holds is sanctified: the party is warded
  while she holds position — the blessing leaks), **The
  Vessel's Calm** (while a gestation is charged, her Faith
  reserve rebuilds faster — a vessel at purpose is a
  battery at rest; contracts §13.4).
- **Disobedience act.** Presenting — turning and offering
  herself to the nearest enemy, positioning spent by the
  craving. At deep tiers: moving to be taken mid-fight, the
  craving spending not just her turn's command but her
  place in the formation.
- **Presentation.** The gestation shows as light, never as
  a body's change: a faint luminous sigil over the womb
  that brightens with the quickening's charge, readable
  through cloth at full charge. Posture stages — early:
  hands resting low over the womb in idle; set: the
  presenting stance enters her walk and her portrait gains
  the far look of a girl listening inward; deep: the sigil
  worn openly, and the empty ache (this track's analogue
  of looseness — a manifested or unfilled vessel reads as
  unspent purpose) in her town idle.
- **Town surface.** The shrine's fertility office
  (rite-fees, the quickening rite performed as a service —
  the craving's table form), the rite-keeper (partner
  source, and the liturgy's teacher), a sanctified-goods
  buyer at the market who fences blessed spoils. The
  table is also this track's second arena (Owner ruling,
  walk closure 2026-11-27; contracts §15.8): at table she
  can present to **vent the need** — but the table writes
  no conceptions, pays no blessing, and charges no
  gestation. Only battle writes.
- **Ending flags.** This track's set breaks the
  kept-vs-agency-flip shape the other tracks carry: its
  first two endings are corruption endpoints, the two
  deep states the Owner's admission ruling names, and
  there is no agency-flip ending for the vessel — what the
  flips give the other girls (the barn, the house, the
  loft) this track gives to nobody, because its endings
  are about who is left inside her, not about what she
  runs. ***The Inversion*** (Umbra becomes the outer
  identity and Solenne the inner — the duality flipped
  and locked; contracts §15.8 carries the mechanics) vs
  ***The Reprieve*** (the subjugation: she and Umbra both
  subjugated, blissfully blank, an obedient pleasure doll
  to their owner — a permanent reprieve from every decision
  she ever had to make; contracts §15.8). A **third**
  ending joins them at the walk closure (Owner-authored,
  2026-11-27): the **positive** ending — working name
  ***The Blessed Womb*** *(Pax's proposal, not ruled)* —
  her womb blessed, gestation triggerable by men or
  women, herself ordained as a saint and licensed to
  travel her order's headquarters, bred to her heart's
  content, spreading the nephilim's blessings through the
  order (contracts §15.8; its gate is an open item, none
  ruled).

### 4.6 Track interactions

- **Dominance.** Her highest track is her *dominant* track: it owns the
  majority share of her disobedience table, her deep-tier dialogue
  reordering, and her ending priority. Tracks don't lock each other out;
  they *compete for her*, and the competition is the build.
- **Composite ending.** If three or more tracks reach tier 4+, the
  *Fully Hers* ending unlocks: no single keeper or role — a girl
  conditioned on every axis who knows exactly what she is and negotiates
  her life from inside it. It is the hardest ending to reach by session
  economics (time is finite per campaign) and is treated as the tracks
  system's secret best ending, without framing the single-track endings
  as lesser lives.
- **Triggers can be track-shaped.** A Depth tier's named trigger (§2 of
  the hypnosis design) can be bound to a track: the word doesn't just check
  her trance, it fires that track's craving at full pressure. Enemies who
  learn a *bound* trigger own a remote control for a specific appetite —
  and allies who know it own the antidote (satisfy or soothe her before
  the disobedience table does it for them).
- **Breeding and Bondage share a root.** Both tracks' hidden
  desires end at the same place — *stop deciding* — and differ
  in what answers it: the rope holds her still; the vessel's
  purpose holds her life. A girl deep in both is a girl two
  systems are offering the same mercy, and *The Reprieve*
  (§4.5) is where the two answers meet: it is gated through
  the Brainwashed track ridden to its last gate —
  Blank (§4.3) — as much as through either root track
  (contracts §15.8). The kinship is stated
  here so that ending's shape is not a surprise.
- **The nephilim's advancement is a mark-write, not a
  transfer.** A manifestation writes marks on her dominant
  track (contracts §15.8) — ordinary ledger entries for acts
  that were hers (§13.2 of the contracts doc). Pressure
  stocks still never move between tracks (contracts
  Decision 16); marks are not pressure, and nothing about
  the manifestation touches that law.
- **Dominance and the Inversion.** *The Inversion* (§4.5)
  is the one ending that reads Control Share as well as the
  ledger: Breeding dominant is necessary and not sufficient
  — Umbra must also be ascendant. Contracts §15.8 carries
  the mechanics; the tracks doc states the shape here
  because it is dominance, this section's subject, taken to
  its limit: the dominant track's inner voice stops
  competing for her and simply *is* her.

### 4.7 Extension template (future tracks)

Any kink that fits the frame slots in with no new systems: **act** (the
subspace practice), **install** (the craving + its object), **economy**
(its gold flavor and reliability profile), **agency expression** (its
disobedience act and dialogue effect), **presentation** (3 stages max),
**agency-flip ending**. Named candidates on the shelf, one line each:
~~*Oral* (gag reflex trained away, in shown progression → service-blowjob
mastery economy);~~ ~~*Exhibition* (being
seen → performance fees, reputation system hook);~~ ~~*Feet* (worship given
and received → court-intrigue recon skills).~~ Each waits for its own
per-heroine hidden-desire line before it ships for that character.

**Admitted from the shelf — *Bondage* (Owner ruling,
2026-11-27 00:48 PT).** Bondage is struck from the candidates
above: it is a full track at §4.4, its dynamics at contracts
§15.7, on Solenne's hidden-desire line written at §4.4's
head. Its shelf note survives here as the record of its first
shape — *the rope-bunny inversion: escape-artist and
contortion skills — the track that pays in freedom* — and
§4.4 keeps the inversion (Slipknot) while ruling the
craving's object to be the holding, not the escape.

**Admitted new — *Breeding* (Owner ruling, 2026-11-27
01:03 PT).** Breeding was never a shelf candidate and is
struck from nothing: it was proposed and admitted in one
ruling, on Solenne's hidden-desire line at §4.5's head,
its spec at §4.5, its dynamics at contracts §15.8. It is
the template's second proof — a kink that fit *act →
craving → economy* with no new systems, its strangeness (a
boon that pays the enemy, a pregnancy that is a
manifestation and never a child) carried entirely by the
existing pattern.

**Shelf proposals advanced — 2026-11-27 (PROPOSAL, not
ruled).** The three remaining shelf candidates — *Oral*,
*Exhibition*, *Feet* — are advanced through this template
and contracts §15.1's six-element pattern, each with its
per-heroine hidden-desire line for Solenne, in
docs/design-setting.md §11. They are proposals awaiting the
Owner's ratification, written in design-setting.md so this
doc's ruled text stays untouched until a ruling lands; if
the Owner admits any of them, its spec lands here under the
Bondage/Breeding pattern above.

**Disposition — Owner ruling, 2026-11-27 03:50 PT
(extension 03:52 PT).** The three proposals advanced
above are disposed, and the one lines at this section's
head are struck accordingly. *Feet* is **rejected
entirely** — no track, no sensitivity, no flavour; its
line is struck and nothing replaces it. *Oral* and
*Exhibition* are **rejected as tracks**; their lines are
struck as candidate lines, and the two — with *Anal*,
new in the same ruling, and six more dimensions from
the 03:52 PT extension (impact, blindfolds, gags, worn
insertables, restraint wear, spell-vibration) — are
re-founded as **longitudinal sensitivities** at
contracts §17: growth dimensions beside the tracks, not
paths under this template, and no spec for them lands
here. This template's waiting rule stands for any later
candidate; the shelf's named candidates are now none.
The full struck proposals are kept at
design-setting.md §11.

---

## 5. The Untouched Path — abstinence as hard mode (studio-specified)

The counter-design: a **vow** she can swear at the church (tier-priced like
everything in that building — the town sells both directions of her mind,
and this is the third direction: neither).

**The vow.** She will not pleasure herself. Self-play actions lock. The
vow is *specifically* about her own hands (fork, §7): partner and enemy
conditioning still exist in the world, and every point of it feeds
Temptation at double rate — a pure run declines the world too, which is
what makes it hard mode rather than a checkbox.

**The small running benefit (deliberately small).** Per expedition day the
vow holds: **Resolve** +1 stack (cap 10): +2% XP and +1% crit per stack,
a Depth-session discount, and one Resolve can be *spent* to auto-pass a
disobedience roll. On paper this is worse than any track's session
economy. It is meant to be. The vow is not an income strategy; it's a
siege she wins by still being standing at the end.

**Temptation — the pressure the player feels.** Temptation (0–100) is the
hero feeling it, rendered so the player manages a person, not a meter:

- Gains: every lust attack landed (+2), every unmet craving tick from any
  installed track (+3/day — tracks installed *before* the vow become its
  difficulty setting), every subspace entry for Depth purposes (+5),
  every Odile-first dialogue the player vetoes (+1 — *saying no costs*).
- Rendering: internal-voice intrusions escalate by band (glances → lines
  → Odile arguing in full sentences during other scenes), her idle in
  town shifts (restless, then flushed, then a girl holding herself very
  still), and the vow's UI needle is the only gauge in the game that
  *trembles*. The player should feel their own resolve being spent —
  that's the design working.
- At 100: nothing happens immediately. At the *next rest*, she must pass
  a Resolve check (stacks are the dice pool). Fail, and she breaks the
  vow herself — an autonomous self-play scene the player watches rather
  than directs, Temptation resets to 40, Resolve empties, and the track
  Odile chose for her (her dominant craving) gains a full tier's worth of
  conditioning at enemy-imprint rate. Failure is content and a build
  swerve, never a game over: the game is very interested in what she does
  the morning after — re-swear (once, at double price) or walk the tracks
  like everyone else.

**The final payoff (worth the hard mode).** Milestone keeps pay out so the
run isn't all-or-nothing: vow held through campaign thirds → at each, one
*major* permanent boon, escalating:

1. **First third — Stillwater Mind:** once per expedition, completely
   clear her Lust. (The vow's answer to the expedition clock: she bought
   her own sink.)
2. **Second third — The Untempted Eye:** Second Sight without Depth —
   she sees conditioning, triggers, and hidden desires in others, having
   bought with refusal what the deep girls bought with surrender. Mirrors
   optional.
3. **Final third, held to the ending — the Untouched Ending and the
   Crown of Resolve:** a permanent stat package (+2 all, the largest
   single award in the game), the unique ending in which she breaks the
   curse *by out-waiting it* — Odile not exorcised but out-negotiated,
   present, furious, and (the text is explicit) a little proud of her —
   and a New Game+ unlock: **Odile Mode**, playing the campaign from the
   alter ego's side with all tracks pre-installed at tier 2 and the vow
   inverted (her Temptation is *other people's* restraint).

The payoff is worth it in the only currencies this game respects: the
strongest single mechanical award, an ending no track-build can reach,
and the NG+ mode. The cost is a campaign of saying no while the game
makes yes pay gold, stats, and skills in front of you. That asymmetry —
tracks pay *now*, the vow pays *at the end* — is the whole design, and
it's why Temptation has to be felt rather than merely counted.

---

## 6. Surfaces and production notes

- **UI.** One new screen: the **Body & Tracks wheel** — her portrait,
  five track dials with tier pips, craving clocks, Depth
  pips, and — only while sworn — the Temptation needle. In combat nothing
  new is drawn: cravings express through the existing Battle-Lust bar and
  disobedience system, which is the point — this system lives inside the
  design basis's machinery, not beside it.
- **Audio (torori).** Subspace sessions are the conditioning kit's first
  consumer: induction voice, whisper/affirmation loops (in-house
  production gaps, already catalogued), the identical trigger snap. Track
  sessions key their reaction audio to the act and tier via the studio's
  reaction-profile system (buildup readable by sound, peaks synced to
  events) — a tier-5 session should *sound* conditioned, not just read so.
- **Numbers are starting values.** Session gains (4/7/10), benefit rolls
  (55% / 12%+1% / 5%+1%), craving periods (6 − tier days), Temptation
  gains — all first-pass tuning for a playable prototype, stated so they
  can be argued with concretely.
- **What this resolves from the hypnosis design's forks.** Fork 1 (who
  conditions her): answered structurally — *she does, partners do, and
  enemies do*, at different rates with different residue. Fork 2
  (reversibility): tracks inherit the near-ratchet — cleansing exists per
  track (partner-imprint flavor and one tier at a time, church-priced);
  the ratchet's weight is the design. Fork 3 (Odile's veto): unchanged —
  veto at a Lust cost, never free, never impossible.

## 7. Open forks

1. **Names. RESOLVED (the studio, 2026-10-26).** Title **MoonDeep**;
   heroine **Odette**, alter ego **Odile** (§1).
2. **Vow scope.** This draft scopes the vow to self-pleasure (partner/
   enemy input feeds Temptation double). Alternative: a *total* vow
   (any orgasm breaks it) — harder, cleaner, probably the true hard mode;
   it changes §5's Temptation table.
3. **Party scope.** Battle-Lust in the design basis is party-wide; this draft specs
   tracks for the heroine, with §4.1's Gentle Hands as the first bridge.
   Do party members get full track sets (a build matrix per girl, per the
   studio's per-heroine hidden-desire rule) or heroine-only depth with
   party members on Lust alone?

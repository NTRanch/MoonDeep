# MoonDeep — evaluation and modular plan (D-1261)

**Status: DRAFT for the Owner's gate. Nothing here is built, and
nothing in this repository was changed except this file.** Written
2026-11-10. Gate numbers are proposals; a plan never declares a
keeper.

**Evidence basis.** Read at `008c1b0` (2026-10-26; 1 commits,
16 tracked files). **Read, not run**: no build, test or
playthrough was executed for this plan, so every state claim below
is the repository's own statement unless marked *seen* (a file was
opened and the fact is in it).

**The template referred to** is the studio template, `phorge`
repo, `docs/STUDIO-TEMPLATE.md` (stages T0–T9; a ❄ freeze point is
where a proposal becomes hashed data). The quality target is the
estate's bar library — all seven families — measured, when the
instrument exists, by the motion-study instrument (fathom plan
§6). No title is claimed to be at the bar by this document.

## What it is

A painterly fantasy adventure RPG built on two coupled systems: an
expedition clock that never decays in the field and forces the
retreat to town, and a campaign-long ratchet beneath it. 18+; adult
characters.

## Where it stands

| Fact | Basis |
|---|---|
| One commit (2026-10-26): design documents, one image, no code | seen |
| README: design complete and approved; build commissioned; nothing playable | seen |
| Slate: Rust · Bevy · 2D stills · VN *(genre assumed)*; M / R2 / Text-Systems moderate (79 plates landed, candidate) / T1 *assumed* / D1 / P1 / Y1 | phorge slate |

Note: the slate scores P1 (one rung from playable); this tree has
no code. One of the two is ahead of the other — the plates and any
build may live outside this repository.

## How the studio template applies

T0 exists as a slate row with two *assumed* cells. T2 not needed
(original design). T3: an ardor project is the natural home for
the two systems' canon. T4 → T5: painterly plates are the still
lane — drafts freeze to accepted plates with identity receipts.
T6: Bevy route; the stills pipeline is the reuse claim.

## Extraction lessons it consumes

State-system specs for coupled-meter designs (NTRanch-lane E2, E3)
as comparison points; parallax-plate and still-presentation
grammar from the bar library is thin (the library is 3D motion) —
**the bar for painterly stills is not defined by the library**, and
that is a gap to name.

## Modules

- **N1 — Reconcile slate and tree**: where are the 79 plates and
  what is built? Evidence or the P grade drops.
- **N2 — Systems crate (D0/D1)** for the two coupled systems, RON
  tables, replay hash.
- **N3 — Plate manifest**: every plate hashed with provenance.
- **N4 — Shell binding** to the template.
- **N5 — A stills bar**: propose what "bar" means for this medium.

**Pick-up order.** N1, N2, N3; N5 is a question for the Owner.

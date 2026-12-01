# Gate record — moondeep-candlelit-chamber freeze (G-L1 gap-build)

Frozen 2026-12-01 from the Route E exemplar
(`environments-route-20261129/exemplars/moondeep/`, exemplar manifest
sha256 7ecb9cd8b94df4853f36e5244f98f104e66ce40187f027846c8cb497449cf638) under the
`environment-package/1` layout (ROUTE-DESIGN §5).

| Gate | Status | Evidence |
|---|---|---|
| Source integrity | TRIPPED | every copied file's sha256 equals the exemplar manifest's own entry (asserted in the freeze script before copying) |
| Band decode + size | TRIPPED | all four bands decode at 960x540 (delivery size; NEAREST upscale of the 480x270 authoring canvas, as the exemplar build saved them; asserted in the freeze script) |
| Lock recompute | TRIPPED | lock.json canonical bytes hash to lock_sha256 d89c331caf37464f992d5b0454bd10923150631c47b1fcf09f113aed83038653; its palette/light hashes equal the exemplar manifest's entries |
| Twin freeze | TRIPPED | the freeze script run twice produces byte-identical trees (diff -r clean; run by the lane, output in BUILD-GL1-RECORD.md) |
| Package gates E-G1..E-G9 | HELD-UNTESTED here | they ran on the exemplar at its own gate (10/10 PASS, environments-route-20261129/RECORD.md) and are inherited by hash, not re-run; the shell re-verifies file hashes + band table + lock at load (Route E §6) |
| Art class | CONSTRUCTION | the exemplar's class, carried verbatim; no finished claim |

Band-table decisions (named, not silent):
- `floor.png` freezes as band **stage** (b3): it is the surface
  characters stand on; the exemplar composite plants the character
  on it.
- Draw order far(0) -> stage(1) -> mid(2) -> near(3) is the
  exemplar composite's own order (mid's furniture stands on the
  stage surface and draws over it). Scroll factors keep the Route E
  standard values (0.25 / 1.00 / 0.50 / 1.50).
- No sky band: declared absent in the table.
- The stage band ships RGBA: the floor layer occupies only
  y>=196/270 by construction (delivery y>=392); above that line
  the source is pure-black construction padding (asserted
  pixel-for-pixel at freeze time) and the frozen band is
  transparent there, so draw-order alpha compositing reproduces
  the exemplar composite. This is the one band whose frozen bytes
  differ from its source layer's bytes; the difference is the
  alpha channel only.

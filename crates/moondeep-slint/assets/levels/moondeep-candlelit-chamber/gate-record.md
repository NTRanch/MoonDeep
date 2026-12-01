# Gate record — moondeep-candlelit-chamber PLATE freeze (G-L1 follow-on)

Frozen 2026-12-01 from the MoonDeep moonwell plate
(`crates/moondeep-slint/ui/assets/bg.jpg`, sha256 563c89d4099d88a95887a5a5e39a2431cdfc00ed7c6db43cc6bbabcc2a738a2a),
decomposed into bands under the `environment-package/1` layout
(ROUTE-DESIGN §5) by decompose_plate.py (depth-mask split via the
estate tool env_layers.py). This freeze supersedes the G-L1
exemplar freeze for this scene on the Owner's eye verdict
(2026-12-01 13:53 PT: the exemplar bands do not read as the same
scene as the plate).

| Gate | Status | Evidence |
|---|---|---|
| Source integrity | TRIPPED | the plate's sha256 is pinned above and asserted at freeze time; the slice geometry was verified against the G-L1 pack's static-route frame (offset 820, MAE 1.2) |
| Partition | TRIPPED | env_layers' partition gate: the authored depth mask covers every delivery pixel exactly once |
| Round trip | TRIPPED | the shipped bands, composed in draw order, reproduce the plate slice pixel-identically (0 differing pixels, counted mechanically) |
| Completion accounting | MEASURED | far 422326 original / 56400 completed px; stage 40790 / 492; mid 36299 / 1066; near 18985 / 0 (of 518400 frame px). Completed pixels sit only where a nearer band is opaque at zero offset |
| Palette census | TRIPPED | palette.json is generated from the plate by median-cut census; the freeze refuses if a cluster centre drifts >12 from its recorded value |
| Lock recompute | TRIPPED | lock.json canonical bytes hash to lock_sha256 5e025c8df432f713088e0cc3acf0736334478fd788b07571e623a5f7a27e7033; its palette/light hashes are the frozen files' own |
| Twin freeze | TRIPPED | the freeze script run twice produces byte-identical trees (diff -r clean; run by the lane, output in PLATE-PACKAGE-RECORD.md) |
| OE-1b census | MEASURED | ambient loop (24 frames @ 12 fps) generated from the package still under ambient.json's spec: max adjacent-frame mean-luma step 0.001402 vs the 0.08 ceiling; loop seam 0.006635; amplitude-gated polarity reversals 0 |
| Art class | CONSTRUCTION | the plate is finished festival art; the package is construction-class until the Owner's eye admits it |

Band-table decisions (named, not silent):
- The band table is the G-L1 table, unchanged: far (scroll 0.25,
  draw 0), stage (1.00, draw 1), mid (0.50, draw 2), near (1.50,
  draw 3, foreground); figure slot after the last non-foreground
  band; sky declared absent (the far band carries the wall and
  the window sky).
- The stage band's region is the plate's floor (below the
  wall-base ledge's bottom edge), the plate's own geometry.
- far ships opaque (RGB), as the exemplar's far did: its pixels
  are the plate's wherever far is the assigned band, the plate's
  floor pixels verbatim beneath the stage region, and
  diffusion-completed content beneath the lantern/post
  footprints (parallax reveal margins only).

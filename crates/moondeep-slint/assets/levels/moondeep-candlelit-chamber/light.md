# Light record — MoonDeep candlelit chamber

- **Sources (named):** main candle stand, viewer's LEFT of the character
  (3 candles, x≈300/960, flame y≈300/540); secondary stand viewer's RIGHT
  (x≈690/960) at ~55% strength; cool moonlight through the arched window
  (far left) as shadow accent only — it does not light the character.
- **Field:** one radial warm field centred between the stands, centred
  slightly left (main-source bias): warm multiply (1.06, 1.00, 0.90) at
  pool centre falling to (0.78, 0.76, 0.88) in far corners; the falloff
  is STEPPED into 5 bands (pixel-staging discipline, no smooth gradient
  in the chamber layers).
- **Grade (BG-UNIFY-1 move):** the field is applied ONCE, over the fully
  composited frame — chamber layers AND character together — after
  compositing. No element, including the character, carries a private
  grade. A left-to-right warm bias (extra +6% warm on the character's
  left third) is part of the same single field, not a character grade.
- **Pools:** stepped warm light pools on the floor under each stand and
  under the character's feet (pool_hi/mid/lo from palette.json).
- **Ambient:** candle light intensity modulated by value noise at
  ±6% (ambient-life technique 3 — never a hard cut); flame glyph size
  may vary more than the light does. Dust motes drift only inside the
  pool/shaft volumes.
- **OE-1b:** flicker is aperiodic value noise, low frequency; no periodic
  luminance oscillation. Verified numerically in VERDICT.md.

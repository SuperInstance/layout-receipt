# layout-receipt guide

## Why a digest exists

`pack-layout` `arrange` names the layout, the f32 values, the pad count, and the slot map. It does not hash that arrange. A later quantize or decode can name a different layout unless the caller stores a receipt.

## Canonical form

Layout names canonicalize to `Flat`, `RecordPad`, `FieldSplit`, `CellGrouped`, and `MixedFullFlat`. Stream values hash as f32 bits. Pad slots stay `slot pad`.

## Two layouts

The same two `x,y` records arranged as `Flat` and as `FieldSplit` emit two receipts. A `FieldSplit` receipt presented as `Flat` refuses.

## origin-tile

`origin-tile` packs one hardcoded x-then-y order and already digests packed NVFP4 bytes. Labeling that payload `RecordPad` or `FieldSplit` refuses.

## Caller job

1. Arrange with `pack-layout`.
2. Copy the result into `ArrangeView`.
3. Store `receipt`.
4. On quantize or decode, call `admit_later` with the named layout.

# Isoliner Scene for Windows x64

## Open the sample model

1. Extract the complete [0.5.1 release](https://github.com/Valery35/isoliner-scene/releases/tag/v0.5.1). Keep the bin and examples directories together.
2. Run `bin/isoliner-scene.exe` and open `examples/base.i3dscene`. Match a body name to the `row_id` column in `examples/ledger.csv`.
3. Check its volume against the ledger. Add the volumes for a single model. The total should be 240 m³.

## Compare the three cases

| File in examples | What to check |
|---|---|
| base.i3dscene | The seam pinches out at 16 m |
| moved.i3dscene | The pinch-out moves to 19 m. Boundaries change while the total stays at 240 m³ |
| no-assay.i3dscene | The seam assay is missing. Keep a missing observation distinct from a measured zero |

Use the same viewpoint and vertical exaggeration in each case. If the totals differ, check that you have included rows from only one model. All three examples are synthetic.

## View your own scene

In Isoliner3D for QGIS, open the surfaces and solids and export an `.i3dscene` file. Open it in the standalone viewer. Check visibility, transparency and vertical exaggeration. To change the geometry, edit the original layers and export again.

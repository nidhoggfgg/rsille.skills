# Companion packages

| Task | Package and entry point |
| --- | --- |
| Highlight source code in a viewer | `rsille-syntect` produces styled lines for `CodeViewer::from_lines`. See the [code viewer reference](components.md#content-and-feedback). |
| Render mathematical notation | `rsille-typst` renders formulas to a reusable `RasterCanvas`. See the [formula guide](typst.md). |
| Run the bundled demos | `rsille-playground` provides the `rsille` executable. From the framework checkout, run `cargo run -p rsille-playground -- --help` to list its commands. |
| Diagnose raster output in the user's terminal | Run `rsille doctor --plain` for a text report or `rsille doctor --backend sixel` for a visual check. In the interactive view, press `b` to switch protocols when both Kitty and Sixel are available. |

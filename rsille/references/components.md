# Component and layout catalog

Use this catalog **before implementing a UI feature** to find an existing rsille
component. It covers the public widget and layout constructors in **rsille 3.4.3**,
plus `VirtualList::new`. Import `rsille::tui::prelude::*` for the constructors below.
Names in constructor arguments describe the required input; they are not literal
variables supplied by the framework. Add `::<Msg>` when message inference needs help.

The linked examples and source files are from the upstream `v3.4.3` tag. For exact
method signatures, consult the source matching the application's resolved rsille
version. In applications, import TUI APIs through `rsille::tui`; adapt example
imports accordingly. This catalog remains usable when installed without a
framework checkout.

## Find a component by need

- [Controls](#controls): button, text field, multiline editor, checkbox, switch,
  radio group, searchable select, date picker. 输入、表单、选择。
- [Collections](#collections): list, table, tree, filesystem entries, virtual rows.
  列表、表格、树、文件浏览、大数据。
- [Navigation](#navigation): tabs, menu, command palette. 标签页、菜单、命令面板。
- [Content and feedback](#content-and-feedback): text, code, logs, diffs, Markdown,
  progress, spinner. 文本、代码、日志、差异、进度。
- [Containers and layout](#containers-and-layout): panels, dialogs, flex, grid,
  scrolling, splits, overlays, portals, floating windows. 布局、弹窗、滚动、浮窗。
- [Graphics and motion](#graphics-and-motion): Unicode canvas, Kitty/Sixel raster graphics,
  Typst math, visual effects, transitions, captured dragging. 绘图、公式、动画、拖拽。
- [Sizing and layout methods](#sizing-and-layout-methods): per-component builders,
  argument types, sizing exceptions, and placement helpers.
- [Composition and missing names](#composition-and-missing-names): charts, toasts,
  custom controls, and helper types that do not draw themselves.

## Controls

| Need and entry point | Key configuration, messages, and boundaries | Example |
| --- | --- | --- |
| Action: `button(label)` | `.on_click(|| Msg::Action)`, `.disabled(bool)`, `.variant(ButtonVariant::Primary)`; keyboard and pointer activation. | [button][button] |
| Single-line editor: `text_input()` | `.value(text).on_change(Msg::Edit)`, `.on_submit(Msg::Submit)`, `.placeholder(...)`, `.border(BorderStyle::Rounded)`; `TextInputVariant::Password` masks display, not callback values. | [text_input][text_input] |
| Multiline editor: `textarea()` | `.value(text).on_change(Msg::Edit)`, `.height(rows)`, `.on_submit(...)`; Unicode editing and scrolling. `TextAreaVariant::Borderless` removes its border. | [textarea][textarea] |
| Boolean option: `checkbox(label)` | `.checked(bool).on_change(Msg::Checked)`; callback receives the new `bool`. | [checkbox][checkbox] |
| Boolean switch: `switch(label)` or `toggle(label)` | Both construct `Switch`; `.checked(bool).on_change(...)`. `toggle` is an alias, not a different widget. | [switch][switch] |
| Visible single choice: `radio_group()` | `.options([RadioOption::new(value, label), ...]).selected(value).on_change(...)`; callback receives `String`. | [radio_group][radio_group] |
| Expandable single choice: `select()` | `.options([SelectOption::new(value, label), ...])`, `.searchable(true)`, `.search_mode(SelectSearchMode::Fuzzy)`, `.on_change(...)`; options open inline. | [select][select] |
| Date navigation: `calendar(initial_date)` | `CalendarDate::new(year, month, day)` returns `Option<CalendarDate>`; `.on_change(...)` and `.on_submit(...)` receive dates. | [calendar][calendar] |

Text fields, checkboxes, and switches need changed values written into application
state and supplied back on the next view. Selection APIs are not interchangeable:
`select` stores its committed value internally and has no `.selected(...)` builder;
`radio_group` and `tabs` accept `.selected(...)` as a preference, with existing
internal navigation state taking precedence. `calendar` takes an initial date.
Give these controls stable keys; inspect their state APIs before implementing a
programmatic selection reset.

## Collections

| Need and entry point | Key configuration, messages, and boundaries | Example |
| --- | --- | --- |
| Navigable rows: `list()` | `.items([ListItem::new(id, label), ...])`, `.height(...)`, `.on_change(...)`, `.on_submit(...)`; `.multi_select(true).on_selection_change(...)` reports selected IDs separately from the navigation cursor. | [list][list] |
| Columns and rows: `data_table()` | `.columns([DataTableColumn::new(title).id(id), ...]).rows([DataTableRow::new(id, cells), ...])`; filtering, sorting, hidden columns, row/cell navigation and multi-selection. | [data_table][data_table] |
| Hierarchy: `tree()` | `.items([TreeItem::new(id, label).child(...), ...])`; expansion, `.on_change(...)`, `.on_submit(...)`, and optional `.on_selection_change(...)`. | [tree][tree] |
| File hierarchy: `file_explorer()` | `FileExplorerItem::file`, `directory`, or `lazy_directory`; `.items(...)`, `.on_open(...)`, `.on_load_children(...)`, multi-selection. The application supplies entries and performs filesystem I/O. | [file_explorer][file_explorer] |
| Large or lazy datasets: `VirtualList::new(source, &state, config, row_builder)` | `source: Arc<S>` implements `DataSource`; use `VirtualListState`, `VirtualListConfig`, and `RowData::{Ready,Loading,Failed}`. `.on_change(...)` returns the next state. | [extensions][extensions] |

For tables, `.filter_query(query)` searches filterable columns, or all cells when
none are marked filterable. `.sort(DataTableSort::new(column_id, direction))`
compares cell text lexicographically; sort numeric/domain values in application
code when needed. `.navigation_mode(DataTableNavigationMode::Cell)` enables cell
navigation with `.on_cell_change(...)`. `.active_row(...)` and `.selected_ids(...)`
support controlled state; keep row IDs stable through filtering and sorting.

Use `VirtualList` when building every row would be expensive. Its row builder is
`|index, RowData<S::Item>, selected| -> widget`; configure fixed `row_height`,
viewport `height`, and `overscan`. Store the state received by `.on_change(...)`
before rebuilding. Rows outside the retained window unmount. A `log_viewer`
accepts all supplied log lines; it is not a replacement for virtualized loading.

## Navigation

| Need and entry point | Key configuration, messages, and boundaries | Example |
| --- | --- | --- |
| Tab strip: `tabs()` | `.tabs([TabItem::new(value, label), ...]).selected(value).on_change(...)`; the application renders the active page separately. | [tabs][tabs] |
| Action menu: `menu()` | `.items([MenuItem::new(id, label), ...])`, `.on_select(...)`, `.on_close(...)`; positioning or modal behavior comes from a container. | [menu][menu] |
| Searchable commands: `command_palette()` | `.items([CommandItem::new(id, label).keywords(...), ...])`, `.search_mode(...)`, `.on_submit(...)`, `.on_close(...)`; filtering is built in. | [command_palette][command_palette] |

To share commands between hotkeys and a palette, use `CommandRouter` with
`App::with_commands_from(...)`; build palette items from the same router and
dispatch the selected ID in update. The [extensions example][extensions] also
shows a palette anchored to a button using `PortalLayer`.

## Content and feedback

| Need and entry point | Key configuration and boundaries | Example |
| --- | --- | --- |
| Text: `label(text)` | `.fg(...)`, `.bold()`, `.align(...)`, `.wrap_word()` or `.wrap_char()`; sizing uses terminal cells. Takes a string, not a `Text` tree. | [label][label] |
| Code: `code_viewer(code)` | Scrollable plain text with `.line_numbers(true)` and `.height(...)`. Use `CodeViewer::from_lines` for styled code. | [code_viewer][code_viewer] |
| Logs: `log_viewer()` | `.lines([LogLine::new(LogLevel::Info, message), ...]).height(...)`; read-only scrolling with level styling. The application appends/collects log data. | [log_viewer][log_viewer] |
| Existing diff: `diff_viewer(diff_text)` | `.height(...)`; read-only styling for additions, deletions, and hunk headers. Does not calculate a diff between files. | [diff_viewer][diff_viewer] |
| Markdown: `markdown_viewer(markdown)` | `.height(...)`; lightweight line-based styling for headings, lists, quotes, and backtick lines. Delimiters remain visible; not a full Markdown renderer. | [markdown_viewer][markdown_viewer] |
| Completion fraction: `progress_bar(value)` | `value: f64` is a zero-to-one fraction; `.label(...)`, `.width(...)`, and variants through `ProgressBarVariant`. | [progress][progress] |
| Busy indicator: `loading_indicator()` | `.label(...).frame(index)`; the application advances the frame, e.g. with `App::on_frame`. It does not animate itself. | [loading_indicator][loading_indicator] |
| Separator: `divider()` | `.horizontal()` or `.vertical()`, optional `.text(...)` and `DividerVariant`. | [divider][divider] |
| Empty space: `spacer()` | `.fixed(width, height)`, `.min(...)`, `.flex(...)`, or `.fill()` for layout spacing. | [spacer][spacer] |

For syntax highlighting, add `rsille-syntect = "0.1.0"`. When the source or
language changes, store `rsille_syntect::highlight(source, "rs").into()` in
an `Arc<[Line<'static>]>` field. In the view, pass a cheap clone to
`CodeViewer::<Msg>::from_lines(state.lines.clone())`. The highlighter accepts a
language name or file extension and uses plain text for unknown languages.

## Containers and layout

For a popup inside the application's widget tree, use the containers below.
For a panel that stays above a live child shell, use a [shell overlay](shell-overlay.md).

Sizes, padding, gaps, and offsets are terminal cells. Containers accept children
with `.child(...)` unless the entry point below explicitly takes a base/child.
Sizing builders vary by concrete widget; do not assume every widget has `.width()`.

| Need and entry point | Key configuration and boundaries | Example/source |
| --- | --- | --- |
| Linear flex: `row()` and `col()` | `.child(...)`, `.gap(...)`, `.padding(...)`, `.align_items(...)`, `.justify_content(...)`. | [flex][flex] |
| Two-dimensional tracks: `grid()` | `.columns("24 1fr").rows("auto 1fr")`, `GridPlacement` for one-based explicit positions; a subset of CSS grid track syntax. | [grid][grid] |
| Shared-area layers: `stack()` | `.child(...)`; paints children in insertion order in the same allocation. | [stack][stack] |
| Bordered section: `panel()` | `.title(...).padding(...).child(...)`, `.gap(...)`; not `panel(child)`. | [panel][panel] |
| Dialog content: `dialog()` | `.title(...).size(...).child(...)`; includes a Tab focus trap. Use overlay for placement or a modal portal layer for popup isolation. | [dialog][dialog] |
| Expand/collapse: `collapsible(title)` | `.child(...)`, `.expanded(bool).on_toggle(...)`, `.retain_state(bool)`; supply the changed expanded value back from state. | [collapsible][collapsible] |
| Local popup: `overlay(base)` | Add `OverlayLayer` with `.layer(...)`; position relative to the base's allocation. | [overlay][overlay] |
| Root or anchored popup: `portal(base)` | Add `PortalLayer::new(widget)` with `.layer(...)`; `.anchor(WidgetId)`, `.modal(true)`, `.on_dismiss(...)`. | [extensions][extensions] |
| Scrollable subtree: `scroll_view(child)` | Choose axes; the parent allocates the viewport. Use `.focusable(true)` for keyboard scrolling; built-in scrollbars handle pointer dragging. | [scroll][scroll] |
| Scrollable text rows: `scroll_lines(lines)` | Convenience `ScrollView` from strings; also use `.focusable(true)` for keyboard scrolling. | [scroll][scroll] |
| Standalone scrollbar: `scrollbar()` | `.content_size(...).viewport_size(...).offset(...)`; display only, no pointer input. Use `ScrollView` for interactive bars. | [scroll source][scroll-source] |
| Resizable two panes: `split(first, second)` | `.horizontal()` for left/right or `.vertical()` for top/bottom; `.sidebar(width)`, `.ratio(...)`, `.min_first(...)`, `.min_second(...)`. Retained split state takes over after initialization. | [split][split] |
| Desktop-like window host: `window_host(base)` | `.window(floating_window(...).key(...))`; manages window activation, ordering, and constrained geometry. Window keys must be stable and unique. | [windows][windows] |
| Movable/resizable window: `floating_window(content)` | `.default_rect(WindowRect)` or controlled `.rect(...)`; `.on_rect_change(...)`, `.on_visibility_change(...)`, `.on_close(...)`. Use `WindowHost` for a managed set. | [windows][windows] |

`PortalLayer::on_dismiss` and window close callbacks emit messages; the application
must update state and remove the relevant description to close it. `OverlayLayer`
positions within its base; use a root `Portal` when a popup must escape a nested
scroll viewport's clipping.

## Graphics and motion

| Need and entry point | Key configuration and boundaries | Example/source |
| --- | --- | --- |
| Graphics in layout: `canvas(draw_callback)` | Callback receives `&mut Canvas` and `CanvasContext`; `.encoding(...)`, `.viewport(...)`, `.on_pointer(...)`. Use world coordinates for encoding-independent plots. | [canvas][canvas] |
| Kitty/Sixel pixels: `raster_canvas(source)` | Owned `RasterCanvas` or `Arc<RasterCanvas>`; `.scale(...)`, `.background(...)`, `.fixed(columns, rows)`. Use `.overlay()` to reveal underlying content through transparent pixels. Configure the raster session for the screen mode. | [raster guide](graphics.md#configure-kitty-or-sixel-output) |
| Formula rendering: `rsille_typst::MathRenderer` | Separate `rsille-typst` dependency; render Typst math to a cached `RasterCanvas`, then use `raster_canvas`. Not a widget constructor or LaTeX parser. | [math guide](typst.md) |
| Widget effects: `visual(child)` | Gradients, sweeps, masks, backdrop effects, `.animation(...)`, `.enter(...)`, `.exit(...)`; the child retains its input behavior. | [visual][visual] |
| Layout/presence animation: `animate(child)` | `.layout(AnimationSpec)`, `.layout_transition(...)`, `.shared(id)`, `.enter(Timeline)`, `.exit(Timeline)`. Use stable keys for identity. | [animated source][animated-source] |
| Captured pointer gestures: `drag_region(content)` | `.on_drag(...)` receives `DragEvent`; use for custom drag handles or draggable content, with cancellation handled explicitly. | [drag source][drag-source] |

Read [graphics.md](graphics.md) for sample/cell/world coordinates, visual timing,
and direct rendering without widgets. `looping_visual_spec(duration)` builds an
`AnimationSpec`; it is not a widget. `CanvasViewport` and `WorldCanvas` transform
and draw graphics but are not separate layout nodes.

## Sizing and layout methods

The tables below list **concrete sizing/layout builders**, verified against
`packages/rsille-tui/src/widgets/` and `packages/rsille-tui/src/layout/`. They are not a shared widget interface.
`None` means no direct sizing builder, not that the widget occupies no space.
Signatures omit `self` and the return type; paired dimensions are width, height.
Dimensions, padding, gaps, and offsets use terminal cells unless noted. Parent
allocation still matters; a size request does not enlarge the terminal.

### Controls, collections, and navigation

| Component | Sizing builders | Important boundaries |
| --- | --- | --- |
| `button` | None | Intrinsic fixed size; `Ghost` is three rows, other variants one. |
| `text_input` | None | Minimum width 20; fixed height 3. No `.width(...)`, `.height(...)`, or `.flex(...)`. |
| `textarea` | `height(u16)` | Clamped to at least 3, including the borderless variant. |
| `checkbox` | None | One row; width depends on label. |
| `switch`, `toggle` | None | Same `Switch` API; one row. |
| `radio_group` | None | Height follows option count, at least one row. |
| `select` | `height(u16)` | Clamped to at least 4. |
| `calendar` | None | Fixed height 10; width 24 with border, 22 without. |
| `list` | `height(u16)` | Clamped to at least 1. |
| `data_table` | `height(u16)` | Clamped to at least 4. `DataTableColumn::width(u16)` sizes a column (minimum 3), not the whole table. |
| `tree` | `height(u16)` | Clamped to at least 4. |
| `file_explorer` | `height(u16)` | Clamped to at least 1. |
| `VirtualList::new` | No sizing builder; pass `VirtualListConfig` | Fields `height: u16`, `row_height: u16` are clamped to at least 1; `overscan: usize` counts retained rows. |
| `tabs` | None | Renders the strip, not the active page. |
| `menu` | `height(u16)` | Clamped to at least 1; no width or flex builder. |
| `command_palette` | `height(u16)` | Clamped to at least 5; no width or flex builder. |

None of the controls, collections, or navigation widgets above has a direct
`.width(...)` or `.flex(...)` builder. Some have built-in flexible constraints;
that does not imply a public flex setter.

### Content, feedback, and graphics

| Component | Sizing/layout builders | Important boundaries |
| --- | --- | --- |
| `label` | `width(u16)`, `height(u16)`, `fixed(u16, u16)`, `constraints(Constraints)`; `align(HorizontalAlign)`, `valign(VerticalAlign)`, `wrap(TextWrap)`, `wrap_word()`, `wrap_char()`, `tab_width(u16)` | Width/height are exact constraints. No direct `.flex(...)`; alignment and wrapping affect text within the allocation. |
| `code_viewer`, `log_viewer`, `diff_viewer`, `markdown_viewer` | Each has `height(u16)` | Clamped to at least 1; no width or flex builder. |
| `progress_bar` | `width(u16)` | **Minimum**, not fixed width; clamped to at least 3 and may grow. One row; no height/flex setter. |
| `loading_indicator` | None | One row; label contributes to width. |
| `divider` | `width(u16)`, `height(u16)`, `flex(f32)`, `fill()`; `horizontal()`, `vertical()`, `text_position(DividerTextPosition)`, `text_spacing(u16)` | Width/height fix an axis. Default horizontal is one row; default vertical is one column. Explicit sizing/flex replaces the orientation-derived constraints. |
| `spacer` | `width(u16)`, `height(u16)`, `fixed(u16, u16)`, `min(u16, u16)`, `flex(f32)`, `fill()` | `min`, `fixed`, and `fill` replace all constraints; call order matters. |
| `canvas` | `width(u16)`, `height(u16)`, `fixed(u16, u16)`, `min_size(u16, u16)`, `flex(f32)`, `constraints(Constraints)` | Width/height fix an axis; `viewport(CanvasViewport)` sets world coordinates, not layout size. |
| `raster_canvas` | `width(u16)`, `height(u16)`, `fixed(u16, u16)`, `min_size(u16, u16)`, `flex(f32)`, `constraints(Constraints)`; `scale(RasterScale)`, `align_x(RasterAlign)`, `align_y(RasterAlign)` | Layout dimensions are cells, not source pixels; scale/alignment control the image within the allocation. |

`Constraints` is data, not a universal wrapper. Its constructors include
`fixed(u16, u16)`, `min(u16, u16)`, `fill()`, and `content()`; its `flex` field is
`Option<f32>`. Only `label`, `canvas`, and `raster_canvas` above expose a
`constraints(Constraints)` setter. The `Widget::constraints(&self)` trait method
reads constraints; it is not a builder. Canvas `min_size` changes only minima;
`fixed` replaces constraints, while `flex` alone does not clear fixed maxima.

### Containers, wrappers, and placement helpers

| Component | Sizing/layout builders | Important boundaries |
| --- | --- | --- |
| `row`, `col` | `gap(u16)`, `padding(Padding)`, `align_items(AlignItems)`, `justify_content(JustifyContent)` | Same `Flex` type; **no** width, height, or flex setter. Alignment is cross-axis; justification is main-axis. |
| `grid` | `columns(&str)`, `rows(&str)`, `template_columns(Vec<GridTrack>)`, `template_rows(Vec<GridTrack>)`, `gap(u16)`, `gap_row(u16)`, `gap_column(u16)`, `padding(Padding)`, `align_items(AlignItems)`, `justify_items(JustifyItems)` | Track sizing, not outer width/height setters. `child_at(widget, GridPlacement)`, `child_area(widget, i16, i16)`, `child_span(widget, i16, i16, u16, u16)` place children; widget arguments implement `IntoWidget<M>`. |
| `stack` | None | Children share the allocation; no width/height/flex setter. |
| `panel` | `padding(Padding)`, `gap(u16)` | No width/height/size/flex setter. |
| `dialog` | `size(u16, u16)`, `padding(Padding)`, `gap(u16)` | `size` fixes both dimensions; no separate width/height setters. Placement belongs to a layer. |
| `collapsible` | `padding(Padding)`, `gap(u16)` | No width/height/flex setter; expansion affects content layout. |
| `overlay` | `layer(OverlayLayer<M>)` | No direct size setter; size/place popup content through the layer. |
| `portal` | `layer(PortalLayer<M>)` | Base supplies constraints; popup size belongs to the layer. |
| `scroll_view`, `scroll_lines` | `content_width(u16)`, `content_height(u16)`, `padding(Padding)`, `axis(ScrollAxis)`, `vertical()`, `horizontal()`, `both()`, `scrollbars(ScrollbarVisibility)` | Same `ScrollView` API; **no `.height(...)` or `.width(...)`**. Content overrides are not fixed viewport dimensions; the parent allocates the viewport. |
| `scrollbar` | `content_size(usize)`, `viewport_size(usize)`, `offset(usize)` | Vertical by default. `Scrollbar::horizontal()` / `Scrollbar::vertical()` are constructors, not chained methods. Length follows viewport size (at least 1); thickness is one cell. |
| `split` | `direction(SplitDirection)`, `horizontal()`, `vertical()`, `ratio(f32)`, `first_size(u16)`, `second_size(u16)`, `sidebar(u16)`, `min_first(u16)`, `min_second(u16)`, `divider_size(u16)` | These size panes, not the outer container; `sidebar` also selects horizontal direction. No width/height/flex setter; retained resize state takes precedence over initial sizing. |
| `window_host` | `padding(Padding)`, `snap_distance(u16)` | Base supplies constraints; window geometry is configured on each `FloatingWindow`. |
| `floating_window` | `rect(WindowRect)`, `default_rect(WindowRect)`, `min_size(u16, u16)`, `max_size(u16, u16)`, `title_actions(u16, impl IntoWidget<M>)` | Controlled vs initial rectangle; title-actions width reserves header space, not window width. No width/height/flex setter. |
| `visual`, `animate` | `layout(AnimationSpec)`, `layout_transition(LayoutTransition)` | Delegate sizing/measurement to the child; `layout` configures animation, not dimensions. Size the child before wrapping. |
| `drag_region` | No sizing builder | Delegates child sizing. `axis(DragAxis)` and `threshold_cells(u16)` configure gestures, not layout. |

Placement helpers are not interchangeable widget sizing APIs:

| Helper | Methods and types | Important boundaries |
| --- | --- | --- |
| `OverlayLayer` | `size(u16, u16)`, `offset(i16, i16)`, `placement(OverlayPlacement)`, `floating(OverlayAnchor)`, `anchored(impl Into<AnchorRect>, OverlayAnchor, OverlayAnchor)`, `z_index(i16)` | `floating`/`anchored` reset offsets and size; apply them first. `size`/`offset` do nothing for `OverlayPlacement::Fill`. |
| `PortalLayer` | `size(u16, u16)`, `anchor(WidgetId)` | No overlay-style offset/floating builders. |
| `GridPlacement` | `column(i16)`, `row(i16)`, `column_span(i16, u16)`, `row_span(i16, u16)`, `area(i16, i16)`, `area_span(i16, i16, u16, u16)` | Position/span data passed to the grid; not a drawable component. |

`MathRenderer` produces raster data; size its `raster_canvas` widget.
`CanvasViewport`, `WorldCanvas`, and `looping_visual_spec` likewise do not add
layout nodes. To size a component without a setter, use parent grid tracks,
split panes, or layer placement as appropriate; do not invent a shared
`.width(...)`/`.flex(...)` chain or assume `panel` adds those methods.

## Composition and missing names

Check the catalog and the version-matched public exports before deciding a
component is missing. In this version there are no exported `slider`, `chart`,
or `toast` widget constructors. Use these composition routes when they fit:

- Charts: `canvas` plus `label` for axes/legends and `row`/`grid` for layout.
  Use `RasterCanvas`/`raster_canvas` for pixel plots on Kitty- or Sixel-capable terminals;
  `rsille-typst` can render equation labels. `progress_bar` is for one completion
  fraction, not a general chart.
- Notifications/toasts: store messages in `NotificationCenter` and render them
  with `panel`/`label` in an `overlay` or `portal` layer. The center stores data;
  it does not render a toast automatically.
- Searchable tables: `text_input` plus `data_table().filter_query(...)`.
- File browser with preview: `split(file_explorer().items(entries), code_viewer(code))`,
  with background tasks for I/O.
- Custom controls: compose existing widgets; implement `Widget<Msg>` only when
  the interaction/measurement/drawing requirements need a new primitive.

`SelectionState`, `ListState`, `ContentViewerState`, and similar
state structs support widgets; they are not widgets themselves. `ModalManager`,
`Navigator`, `NotificationCenter`, `CommandRouter`, `FormState`, and `Store` are
application helpers. `Theme`, `Style`, and `Text`/`Line`/`Span` provide style or
text data rather than mounted UI. Public names are listed in
[prelude.rs][prelude-source], [widgets/mod.rs][widgets-source], and
[layout/mod.rs][layout-source].

[button]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/button.rs
[text_input]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/text_input.rs
[textarea]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/textarea.rs
[checkbox]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/checkbox.rs
[switch]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/switch.rs
[radio_group]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/radio_group.rs
[select]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/select.rs
[calendar]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/calendar.rs
[list]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/list.rs
[data_table]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/data_table.rs
[tree]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/tree.rs
[file_explorer]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/file_explorer.rs
[extensions]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/basics/extensions.rs
[tabs]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/tabs.rs
[menu]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/menu.rs
[command_palette]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/command_palette.rs
[label]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/label.rs
[code_viewer]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/code_viewer.rs
[log_viewer]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/log_viewer.rs
[diff_viewer]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/diff_viewer.rs
[markdown_viewer]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/markdown_viewer.rs
[progress]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/progress.rs
[loading_indicator]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/loading_indicator.rs
[divider]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/divider.rs
[spacer]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/spacer.rs
[flex]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/layout/flex.rs
[grid]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/layout/grid.rs
[stack]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/layout/stack.rs
[panel]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/panel.rs
[dialog]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/dialog.rs
[collapsible]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/collapsible.rs
[overlay]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/layout/overlay.rs
[scroll]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/layout/scroll.rs
[scroll-source]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/layout/scroll.rs
[split]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/layout/split.rs
[windows]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/layout/windows.rs
[canvas]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/widgets/canvas.rs
[visual]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/examples/motion/visual.rs
[animated-source]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/widgets/motion/animated.rs
[drag-source]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/widgets/layout/drag_region.rs
[prelude-source]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/prelude.rs
[widgets-source]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/widgets/mod.rs
[layout-source]: https://github.com/nidhoggfgg/rsille/blob/v3.4.3/packages/rsille-tui/src/layout/mod.rs

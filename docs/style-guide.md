# Aikyatchi style guide

## Sections and layout

### Surfaces

Use `Section` for related content. Give each section a contrasting theme surface and spacing around its contents. Keep section and card outlines borderless. Use the page background, `--ak-surface`, and `--ak-subtle` to distinguish nested areas. Reserve dividers for meaningful boundaries inside an area.

### Layout and theme

Start with `ThemeScope` and use the theme's color, spacing, and radius tokens. Use `.ak-stack`, `.ak-cluster`, or `.ak-grid` for common layouts. Keep headings descriptive and use visible labels for actions and controls.

## Notes and status

### Explanatory notes

Write explanatory notes with `Markdown` and its `[!NOTE]` alert.

```markdown
> [!NOTE]
> Your next import will appear in Recent activity.
```

### Status feedback

Use `Badge` for compact tags and statuses. Pair the tone with explicit text such as **Synced** or **Pending**. Use `Notice` for live feedback such as a save result, and `EmptyState` when there is no content to display.

## Components

| Need | Use |
| --- | --- |
| Actions and navigation | `Button` for actions, `Link` for destinations, and `NavList` or `UnderlineNav` for navigation groups. |
| Forms | `Field` with a labeled native control, `Checkbox`, `SegmentedPicker`, `Slider`, or `SearchInput` as appropriate. |
| Trends, deltas, and shares | `LineChart`, `ColumnChart`, or `PieChart`. Label charts and use a legend when the reader needs to distinguish series or slices. Use column values for short ranges with enough room and leave the data table available for denser ranges. |
| Records and activity | `Table` for structured records and `LogView` for chronological events. Use `Markdown` for prose and its inline tables. |
| Progress and numbers | `ProgressBar` for completion, `LoadingSpinner` for indeterminate work, and `Counter` for changing metrics. |
| Browsing and supplemental help | `Carousel` for horizontal shelves and `Tooltip` for short supplementary hints. Keep essential instructions visible. |

Keep keyboard interaction, reduced-motion behavior, and chart data access available when customizing a component. Check the result at a narrow width in a light and a dark palette.

# Demo and runnable examples

The demo is a standalone Leptos CSR crate in this workspace. It uses the same exports and browser assets you load in a consumer app.

## Run it

From the repository root, with Rust, Bash, Python 3 and `npx` installed:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.130
./demo/build.sh --debug
npx --yes serve demo/dist --listen tcp://127.0.0.1:8080
```

Open [http://127.0.0.1:8080/](http://127.0.0.1:8080/). For optimized static output, run `./demo/build.sh` without `--debug`. A static host should serve `.wasm` with the `application/wasm` MIME type and support byte-range requests for audio seeking. The routes use URL fragments and assets use relative paths, so a subdirectory deployment needs no rewrite rules.

The WebAssembly binary and CLI must use the same `wasm-bindgen` version from the workspace lockfile. You can set `WASM_BINDGEN` to the path of a matching binary. The script respects Cargo's configured target directory.

## Try each page

| Page | What to try | Source |
| --- | --- | --- |
| `#charts/line` | Drag and resize the overview, inspect both series, and switch the preset, curve, and legend. | [Charts](../demo/src/examples.rs) |
| `#charts/columns` | Inspect positive and negative day-to-day changes. | [Charts](../demo/src/examples.rs) |
| `#charts/pie` | Toggle between a pie and donut and inspect the slices. | [Charts](../demo/src/examples.rs) |
| `#charts/radar` | Watch the series expand from the center and inspect the six spokes. | [Charts](../demo/src/examples.rs) |
| `#charts/heatmap` | Watch activity fill across weeks. Hover a tile or tab into the grid and use arrow keys. | [Charts](../demo/src/examples.rs) |
| `#markdown` | Compare the plain quote with the five icon-led alerts. Change header, density, borders, and scrolling for the Markdown and Leptos tables. | [Sample Markdown](../demo/guide.md) and [table options](../demo/src/examples.rs) |
| `#logs` | Filter by source and watch the list resize, including when you choose Other. | [Logs](../demo/src/examples.rs) |
| `#counters` | Increase, decrease, and reset raw, decimal, grouped, and padded metrics. | [Counters](../demo/src/examples.rs) |
| `#navigation` | Hover, focus, and click the sample links. Toggle the sidebar’s persistent highlight to compare it with the moving pill. | [Navigation](../demo/src/examples.rs) |
| `#primitives` | Try text and icon buttons, click or drag the segmented picker, adjust progress, and compare or pause the two spinner timelines. Submit a couple of searches and refocus to view recents. Scroll the release carousel and try the basic, timed, and interactive tooltips with a pointer and keyboard. | [Primitives](../demo/src/examples.rs) |
| `#player` | Play or scrub the bundled 4:45 sample video. Use Skip intro before 0:35, then seek backward to show it again. Try Space, J, L, M, and P for playback, seeking, volume, and Picture-in-Picture. Keep the player idle for five seconds while playing to see the dock hide. Try editing playback speed, using the sample quality list, triggering a card notification, or moving controls in the customizer. | [Media player](../demo/src/examples.rs) |
| `#themes` | Switch to a light palette, revisit the charts, and reload to see the stored selection. | [Themes and demo shell](../demo/src/main.rs) |
| `#style-guide` | Follow the heading outline as you scroll, or jump to a heading with its link. | [Style guide](style-guide.md) |

Below the video examples on `#player`, choose any of the six bundled instrumental tracks from the playlist. Shuffle updates the visible playback order. Seek, skip between tracks, toggle queue repeat, and use the mute button or volume slider. The playhead shows a buffering ring if audio playback has to wait for data. Check **Simulate buffering** to preview the ring at any time.

The demo uses sample learning activity. Theme selection is stored in browser local storage.

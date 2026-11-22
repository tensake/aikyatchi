# Demo and runnable examples

The demo is a standalone Leptos CSR crate in this workspace. It uses the same exports and browser assets you load in a consumer app.

## Run it

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.130
./demo/build.sh --debug
python3 -m http.server 8080 --bind 127.0.0.1 --directory demo/dist
```

Open [http://127.0.0.1:8080/](http://127.0.0.1:8080/). For optimized static output, run `./demo/build.sh` without `--debug`. Serve the contents of `demo/dist` from any static HTTP host. Serve `.wasm` with the `application/wasm` MIME type. The routes use URL fragments and assets use relative paths, so a subdirectory deployment needs no rewrite rules.

The WebAssembly binary and CLI must use the same `wasm-bindgen` version from the workspace lockfile. You can set `WASM_BINDGEN` to the path of a matching binary. The script respects Cargo's configured target directory.

## Try each page

| Page | What to try | Source |
| --- | --- | --- |
| `#charts` | Choose a range with the segmented picker, toggle Step line, move within a date slot, focus the plot and use arrow keys, or open the table. | [Charts](../demo/src/examples.rs) |
| `#markdown` | Compare the plain quote with the five icon-led alerts. Change header, density, borders, and scrolling for the Markdown and Leptos tables. | [Sample Markdown](../demo/guide.md) and [table options](../demo/src/examples.rs) |
| `#logs` | Filter by source and watch the list resize, including when you choose Other. | [Logs](../demo/src/examples.rs) |
| `#counters` | Increase, decrease, and reset raw, decimal, grouped, and padded metrics. | [Counters](../demo/src/examples.rs) |
| `#navigation` | Hover, focus, and click the sample links. Toggle the sidebar’s persistent highlight to compare it with the moving pill. | [Navigation](../demo/src/examples.rs) |
| `#primitives` | Try text and icon buttons, click or drag the segmented picker, adjust progress, and compare or pause the two spinner timelines. Try the checkboxes and volume slider with the keyboard. | [Primitives](../demo/src/examples.rs) |
| `#player` | Hover segmented chapters to inspect preview thumbnails and captions, scrub or toggle buffering to watch the thumb morph into a loading ring, expand the collapsible volume slider, open the settings popover and toggle quality options, trigger hotkey feedback pulses and the floating pill, hide controls to watch subtitles glide down, and drag controls across zones in the bar customizer. | [Media player](../demo/src/examples.rs) |
| `#themes` | Switch to a light palette, revisit the charts, and reload to see the stored selection. | [Themes and demo shell](../demo/src/main.rs) |

The demo uses sample learning activity. Theme selection is stored in browser local storage.

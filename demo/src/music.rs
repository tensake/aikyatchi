use aikyatchi::{
    BufferedRange, Checkbox, MusicPlayerControls, NavActionItem, NavActionList, Section,
};
use leptos::{html::Audio, prelude::*};
use wasm_bindgen_futures::JsFuture;

const TRACKS: [(&str, &str); 6] = [
    ("Coastal Signals", "./music/coastal-signals.mp3"),
    ("Paper Lanterns", "./music/paper-lanterns.mp3"),
    ("Last Train Home", "./music/last-train-home.mp3"),
    ("Blue Hour", "./music/blue-hour.mp3"),
    ("Window Rain", "./music/window-rain.mp3"),
    ("Sunroom", "./music/sunroom.mp3"),
];

fn track_order() -> [usize; TRACKS.len()] {
    std::array::from_fn(|index| index)
}

#[component]
pub(crate) fn MusicDemo() -> impl IntoView {
    let audio = NodeRef::<Audio>::new();
    let track = RwSignal::new(0_usize);
    let order = RwSignal::new(track_order());
    let shuffle = RwSignal::new(false);
    let repeat = RwSignal::new(false);
    let current_time = RwSignal::new(0.0);
    let duration = RwSignal::new(0.0);
    let playing = RwSignal::new(false);
    let buffered = RwSignal::new(Vec::<BufferedRange>::new());
    let buffering = RwSignal::new(false);
    let simulate_buffering = RwSignal::new(false);
    let volume = RwSignal::new(1.0);
    let muted = RwSignal::new(false);
    let failed = RwSignal::new(false);
    let play_request = RwSignal::new(0_u64);

    on_cleanup(move || {
        if let Some(audio) = audio.try_get_untracked().flatten() {
            let _ = audio.pause();
            let _ = audio.remove_attribute("src");
            audio.load();
        }
    });

    let play = move || {
        let Some(audio) = audio.get_untracked() else {
            return;
        };
        let request = play_request.get_untracked() + 1;
        play_request.set(request);
        failed.set(false);
        buffering.set(audio.ready_state() < 3);
        playing.set(true);
        let pending = audio.play();
        leptos::task::spawn_local(async move {
            let result = match pending {
                Ok(promise) => JsFuture::from(promise).await.map(|_| ()),
                Err(error) => Err(error),
            };
            if result.is_err() && play_request.try_get_untracked() == Some(request) {
                playing.set(false);
                buffering.set(false);
                failed.set(true);
            }
        });
    };

    let switch_track = move |next: usize, resume: bool| {
        let Some(audio) = audio.get_untracked() else {
            return;
        };
        play_request.update(|id| *id += 1);
        track.set(next);
        current_time.set(0.0);
        duration.set(0.0);
        buffered.set(Vec::new());
        buffering.set(false);
        failed.set(false);
        audio.set_src(TRACKS[next].1);
        if resume {
            play();
        }
    };

    let advance = move |direction: isize, ended: bool| {
        let order = order.get_untracked();
        let current = track.get_untracked();
        let position = order
            .iter()
            .position(|&index| index == current)
            .expect("the queue contains every sample track");
        let next = position as isize + direction;
        if ended && next == order.len() as isize && !repeat.get_untracked() {
            playing.set(false);
            buffering.set(false);
        } else {
            let index = next.rem_euclid(order.len() as isize) as usize;
            switch_track(order[index], ended || playing.get_untracked());
        }
    };

    let sync_time = move || {
        if let Some(audio) = audio.get_untracked() {
            current_time.set(audio.current_time());
            let seconds = audio.duration();
            duration.set(if seconds.is_finite() { seconds } else { 0.0 });
        }
    };

    let sync_buffered = move || {
        if let Some(audio) = audio.get_untracked() {
            let ranges = audio.buffered();
            buffered.set(
                (0..ranges.length())
                    .filter_map(|i| {
                        Some(BufferedRange::new(
                            ranges.start(i).ok()?,
                            ranges.end(i).ok()?,
                        ))
                    })
                    .collect(),
            );
        }
    };

    view! {
        <Section title="Music player" class="demo-music">
            <audio node_ref=audio src=TRACKS[0].1 preload="none"
                on:durationchange=move |_| sync_time()
                on:timeupdate=move |_| sync_time()
                on:loadedmetadata=move |_| sync_buffered()
                on:progress=move |_| sync_buffered()
                on:play=move |_| playing.set(true)
                on:playing=move |_| buffering.set(false)
                on:canplay=move |_| buffering.set(false)
                on:waiting=move |_| buffering.set(playing.get_untracked())
                on:pause=move |_| {
                    if audio.get_untracked().is_some_and(|audio| audio.paused()) {
                        playing.set(false);
                        buffering.set(false);
                    }
                }
                on:ended=move |_| {
                    if audio.get_untracked().is_some_and(|audio| audio.ended()) {
                        advance(1, true);
                    }
                }
                on:volumechange=move |_| {
                    if let Some(audio) = audio.get_untracked() {
                        volume.set(audio.volume());
                        muted.set(audio.muted());
                    }
                }
                on:error=move |_| {
                    playing.set(false);
                    buffering.set(false);
                    failed.set(true);
                } />
            <div class="demo-music-grid">
                <div class="demo-music-deck">
                    <Checkbox label="Simulate buffering" checked=simulate_buffering
                        on_change=Callback::new(move |checked| simulate_buffering.set(checked)) />
                    <MusicPlayerControls
                        track_title=Signal::derive(move || TRACKS[track.get()].0.to_owned())
                        current_time=current_time duration=duration buffered=buffered
                        buffering=Signal::derive(move || buffering.get() || simulate_buffering.get())
                        playing=playing volume=volume muted=muted shuffle=shuffle repeat=repeat
                        on_play_toggle=Callback::new(move |_| {
                            if let Some(audio) = audio.get_untracked() {
                                if playing.get_untracked() {
                                    play_request.update(|id| *id += 1);
                                    let _ = audio.pause();
                                    playing.set(false);
                                    buffering.set(false);
                                } else {
                                    play();
                                }
                            }
                        })
                        on_previous=Callback::new(move |_| advance(-1, false))
                        on_next=Callback::new(move |_| advance(1, false))
                        on_shuffle_toggle=Callback::new(move |_| {
                            let active = !shuffle.get_untracked();
                            shuffle.set(active);
                            let mut next = track_order();
                            if active {
                                // Keep the current track first and shuffle the remaining tracks.
                                next.swap(0, track.get_untracked());
                                for index in (2..next.len()).rev() {
                                    let pick = 1 + (js_sys::Math::random() * index as f64) as usize;
                                    next.swap(index, pick);
                                }
                            }
                            order.set(next);
                        })
                        on_repeat_toggle=Callback::new(move |_| repeat.update(|enabled| *enabled = !*enabled))
                        on_seek=Callback::new(move |seconds| {
                            if let Some(audio) = audio.get_untracked() {
                                audio.set_current_time(seconds);
                                sync_time();
                            }
                        })
                        on_volume_change=Callback::new(move |level| {
                            if let Some(audio) = audio.get_untracked() {
                                audio.set_volume(level);
                                audio.set_muted(false);
                            }
                        })
                        on_mute_toggle=Callback::new(move |_| {
                            if let Some(audio) = audio.get_untracked() {
                                if audio.volume() == 0.0 {
                                    audio.set_volume(0.5);
                                    audio.set_muted(false);
                                } else {
                                    audio.set_muted(!audio.muted());
                                }
                            }
                        }) />
                    <p class="demo-player-status" role="status">
                        {move || failed.get().then_some("Could not play this sample. Try again or switch tracks.")}
                    </p>
                </div>
                <div class="demo-music-playlist">
                    <h3>"Playlist"</h3>
                    <NavActionList label="Playlist">
                        <For each=move || order.get() key=|index| *index
                            children=move |index| view! {
                                <NavActionItem label=TRACKS[index].0
                                    current=Signal::derive(move || track.get() == index)
                                    icon=move || view! {
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor"
                                            stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                                            <path d=move || if track.get() == index && playing.get() {
                                                "m9 5 11 7-11 7z"
                                            } else {
                                                "M9 18V5l11-2v13M9 9l11-2M9 18a3 2 0 1 1-6 0 3 2 0 0 1 6 0ZM20 16a3 2 0 1 1-6 0 3 2 0 0 1 6 0Z"
                                            } />
                                        </svg>
                                    }
                                    on_press=Callback::new(move |_| {
                                        if track.get_untracked() != index {
                                            switch_track(index, true);
                                        } else if !playing.get_untracked() {
                                            play();
                                        }
                                    }) />
                            } />
                    </NavActionList>
                </div>
            </div>
        </Section>
    }
}

// Progressive enhancement for Aikyatchi's server-rendered and client-rendered markup.
const motion = matchMedia("(prefers-reduced-motion: no-preference)");
const svgNS = "http://www.w3.org/2000/svg";
const clamp = (value, lo, hi) => Math.max(lo, Math.min(hi, value));
const mix = (a, b, t) => a * (1 - t) + b * t;
const ease = (t) => 1 - (1 - t) ** 3;

function tween(duration, paint, complete, easeProgress = ease) {
  let frame = 0;
  let start;
  function step(time) {
    start ??= time;
    const progress = motion.matches && duration > 0 ? Math.min(1, (time - start) / duration) : 1;
    paint(easeProgress(progress), progress);
    if (progress < 1) frame = requestAnimationFrame(step);
    else complete();
  }
  if (motion.matches && duration > 0) frame = requestAnimationFrame(step);
  else step(0);
  return () => cancelAnimationFrame(frame);
}

function svg(parent, tag, className) {
  const node = document.createElementNS(svgNS, tag);
  node.setAttribute("class", className);
  parent.append(node);
  return node;
}

function attrs(node, values) {
  for (const [name, value] of Object.entries(values)) node.setAttribute(name, value);
}

const curveProfiles = {
  straight: [1 / 3, 1 / 3, 2 / 3, 2 / 3, 1],
  smooth: [.5, 0, .5, 1, 1],
  step: [1 / 3, 0, 2 / 3, 0, 0],
};

function linePaths(marks, baseline, curve, profile) {
  let line = "", area = "", segment = "", previous;
  let firstX;
  const finish = () => {
    if (segment) {
      line += segment;
      area += `${segment}V${baseline}H${firstX}Z`;
    }
    segment = "";
    previous = null;
  };
  for (const { x, y } of marks) {
    if (y === null) {
      finish();
      continue;
    }
    if (!previous) {
      firstX = x;
      segment = `M${x},${y}`;
    } else if (profile) {
      const [x1, y1, x2, y2, endY] = profile;
      segment += `C${mix(previous.x, x, x1)},${mix(previous.y, y, y1)} `
        + `${mix(previous.x, x, x2)},${mix(previous.y, y, y2)} ${x},${mix(previous.y, y, endY)}V${y}`;
    } else if (curve === "step") {
      segment += `H${x}V${y}`;
    } else if (curve === "straight") {
      segment += `L${x},${y}`;
    } else {
      const mid = (previous.x + x) / 2;
      segment += `C${mid},${previous.y} ${mid},${y} ${x},${y}`;
    }
    previous = { x, y };
  }
  finish();
  return { line, area };
}

function lineYAt(frame, x) {
  const index = frame.marks.findIndex((mark) => mark.x >= x);
  const end = frame.marks[index];
  if (!end) return null;
  if (end.x === x) return end.y;
  const start = frame.marks[index - 1];
  if (start?.y == null || end.y === null) return null;
  const fraction = (x - start.x) / (end.x - start.x);
  if (!frame.profile && frame.curve === "step") return start.y;
  if (!frame.profile && frame.curve === "straight") return mix(start.y, end.y, fraction);
  const [x1, y1, x2, y2, yEnd] = frame.profile ?? curveProfiles[frame.curve];
  const cubic = (a, b, c, t) => 3 * (1 - t) ** 2 * t * a + 3 * (1 - t) * t ** 2 * b + t ** 3 * c;
  let low = 0, high = 1;
  // Solve the same cubic drawn by linePaths for this horizontal position.
  for (let iteration = 0; iteration < 18; iteration++) {
    const mid = (low + high) / 2;
    if (cubic(x1, x2, 1, mid) < fraction) low = mid;
    else high = mid;
  }
  return mix(start.y, end.y, cubic(y1, y2, yEnd, (low + high) / 2));
}

function initialChartFrame(target) {
  return {
    ...target,
    marks: target.marks.map((mark) => ({
      ...mark,
      y: mark.y === null ? null : target.baseline,
      marker: mark.marker === null ? null : target.baseline,
    })),
  };
}

function chartTransition(from, target, isLine) {
  const old = new Map(from.marks.map((mark) => [mark.key, mark]));
  const next = new Map(target.marks.map((mark) => [mark.key, mark]));
  const leaving = from.marks.filter(({ key }) => !next.has(key));
  const joins = new Map();
  if (isLine && leaving.length) {
    // Collapse disappearing line segments onto their nearest retained endpoint.
    for (const marks of [from.marks, [...from.marks].reverse()]) {
      let neighbor;
      for (const mark of marks) {
        const targetMark = next.get(mark.key);
        if (targetMark?.y != null) neighbor = { from: mark, to: targetMark };
        else if (!targetMark && neighbor) {
          const earlier = joins.get(mark.key);
          if (!earlier || Math.abs(neighbor.from.x - mark.x) < Math.abs(earlier.from.x - mark.x)) {
            joins.set(mark.key, neighbor);
          }
        }
      }
    }
  }
  const plans = [...target.marks, ...leaving].map((mark) => {
    const previous = old.get(mark.key);
    const exits = !next.has(mark.key);
    const join = joins.get(mark.key)?.to;
    return {
      ...mark,
      dot: mark.dot || previous?.dot,
      fromX: previous?.x ?? mark.x,
      endX: join?.x ?? mark.x,
      startY: previous?.y ?? from.baseline,
      endY: exits ? join?.y ?? target.baseline : mark.y ?? target.baseline,
      hasY: mark.y !== null || previous?.y != null,
      startMarker: previous?.marker ?? from.baseline,
      endMarker: exits ? target.baseline : mark.marker ?? target.baseline,
      hasMarker: mark.marker !== null || previous?.marker != null,
      startOpacity: previous?.opacity ?? (previous ? 1 : 0),
      endOpacity: exits ? 0 : 1,
    };
  });
  const sameOrder = leaving.length === 0 && from.marks.length === target.marks.length
    && from.marks.every(({ key }, index) => key === target.marks[index].key);
  const fromProfile = from.profile ?? curveProfiles[from.curve];
  const toProfile = curveProfiles[target.curve];
  const morphCurve = from.profile || from.curve !== target.curve;
  return (t) => {
    if (t >= 1) return target;
    const marks = plans.map((mark) => ({
      key: mark.key,
      x: mix(mark.fromX, mark.endX, t),
      y: mark.hasY ? mix(mark.startY, mark.endY, t) : null,
      marker: mark.hasMarker ? mix(mark.startMarker, mark.endMarker, t) : null,
      opacity: mix(mark.startOpacity, mark.endOpacity, t),
      dot: mark.dot,
    }));
    if (!sameOrder) marks.sort((a, b) => a.x - b.x);
    return {
      ...target,
      marks,
      width: mix(from.width, target.width, t),
      baseline: mix(from.baseline, target.baseline, t),
      line_width: mix(from.line_width, target.line_width, t),
      radius: mix(from.radius, target.radius, t),
      profile: morphCurve ? fromProfile.map((start, i) => mix(start, toProfile[i], t)) : null,
      fillVisibility: mix(from.fillVisibility ?? Number(from.fill), Number(target.fill), t),
    };
  };
}

function enhanceChart(root) {
  const plot = root.querySelector("[data-ak-plot]");
  const series = root.querySelector("[data-ak-series]");
  const guide = root.querySelector("[data-ak-guide]");
  const hoverDot = root.querySelector("[data-ak-hover-dot]");
  const annotations = root.querySelector("[data-ak-annotations]");
  const tooltip = root.querySelector("[data-ak-tooltip]");
  const status = root.querySelector("[data-ak-chart-status]");
  if (!plot || !series || !guide || !annotations || !tooltip || !status) return;
  const controller = new AbortController();
  const events = { signal: controller.signal };
  const isLine = root.dataset.akChart === "line";
  const baseline = svg(series, "path", "ak-chart-baseline");
  const area = isLine ? svg(series, "path", "ak-chart-fill") : null;
  const line = isLine ? svg(series, "path", "ak-chart-line") : null;
  const marksLayer = svg(series, "g", "ak-chart-marks");
  const nodes = new Map();
  let target, displayed, cancel = () => {};
  let pointer = null;
  let keyboardIndex = null;
  let tooltipKey;
  let hoverX = null;

  function placeHoverDot() {
    if (!hoverDot) return;
    const y = hoverX === null || !displayed?.hover_dot ? null : lineYAt(displayed, hoverX);
    hoverDot.hidden = y === null;
    if (y === null) return;
    hoverDot.style.left = `${hoverX / 10}%`;
    hoverDot.style.top = `${y / 3}%`;
  }

  function draw(frame) {
    displayed = frame;
    baseline.setAttribute("d", frame.zero_visible ? `M0 ${frame.baseline}H1000` : "");
    placeHoverDot();
    if (isLine) {
      const paths = linePaths(frame.marks, frame.baseline, frame.curve, frame.profile);
      attrs(line, { d: paths.line, "stroke-width": frame.line_width });
      const fillVisibility = frame.fillVisibility ?? Number(frame.fill);
      area.style.setProperty("--ak-fill-visibility", fillVisibility);
      area.setAttribute("d", fillVisibility ? paths.area : "");
    }
    const present = new Set();
    for (const mark of frame.marks) {
      const drawValue = mark.y !== null && (!isLine || mark.dot);
      if (drawValue || mark.marker !== null) present.add(mark.key);
      else continue;
      let item = nodes.get(mark.key);
      if (!item) {
        item = { group: svg(marksLayer, "g", "ak-chart-mark") };
        nodes.set(mark.key, item);
      }
      item.group.setAttribute("opacity", mark.opacity ?? 1);
      if (drawValue) {
        item.value ??= isLine
          ? svg(item.group, "circle", "ak-chart-dot")
          : svg(item.group, "rect", "ak-chart-column");
        if (isLine) attrs(item.value, { cx: mark.x, cy: mark.y, r: 4 });
        else {
          item.value.toggleAttribute("data-negative", mark.y > frame.baseline);
          attrs(item.value, {
            x: mark.x - frame.width / 2,
            y: Math.min(mark.y, frame.baseline),
            width: frame.width,
            height: Math.abs(mark.y - frame.baseline),
            rx: frame.radius,
          });
        }
      } else if (item.value) {
        item.value.remove();
        item.value = null;
      }
      if (mark.marker !== null) {
        if (!item.marker) {
          item.marker = document.createElement("span");
          item.marker.className = "ak-chart-annotation";
          annotations.append(item.marker);
        }
        item.marker.style.left = `${mark.x / 10}%`;
        item.marker.style.top = `${mark.marker / 3}%`;
        item.marker.style.opacity = mark.opacity ?? 1;
      } else if (item.marker) {
        item.marker.remove();
        item.marker = null;
      }
    }
    for (const [key, item] of nodes) {
      if (!present.has(key)) {
        item.group.remove();
        item.marker?.remove();
        nodes.delete(key);
      }
    }
  }

  function hide() {
    guide.hidden = tooltip.hidden = true;
    hoverX = null;
    placeHoverDot();
    tooltipKey = undefined;
    status.textContent = "";
  }

  function inspect() {
    if (!target?.interactive || !target.marks.length || (!pointer && keyboardIndex === null)) {
      hide();
      return;
    }
    const rect = plot.getBoundingClientRect();
    if (!rect.width || !rect.height) return;
    const fraction = pointer ? clamp((pointer.x - rect.left) / rect.width, 0, 1) : null;
    const index = fraction === null
      ? clamp(keyboardIndex, 0, target.marks.length - 1)
      : Math.min(target.marks.length - 1, Math.floor(fraction * target.marks.length));
    const mark = target.marks[index];
    const x = fraction === null ? mark.x / 1000 * rect.width : fraction * rect.width;
    const y = pointer ? clamp(pointer.y - rect.top, 0, rect.height) : 10;
    if (tooltipKey !== mark) {
      const title = document.createElement("strong");
      title.textContent = mark.label;
      const value = document.createElement("span");
      value.textContent = mark.value;
      tooltip.replaceChildren(title, value);
      for (const detail of [mark.annotation, mark.detail].filter(Boolean)) {
        const row = document.createElement("small");
        row.textContent = detail;
        tooltip.append(row);
      }
      tooltipKey = mark;
    }
    if (!pointer) {
      const message = [mark.label, mark.value, mark.annotation, mark.detail].filter(Boolean).join(". ");
      if (status.textContent !== message) status.textContent = message;
    }
    guide.hidden = tooltip.hidden = false;
    guide.style.left = `${x}px`;
    hoverX = fraction === null ? mark.x : fraction * 1000;
    placeHoverDot();
    const popup = tooltip.getBoundingClientRect();
    const left = x + popup.width + 14 <= rect.width ? x + 14 : x - popup.width - 14;
    const top = y + popup.height + 12 <= rect.height ? y + 12 : y - popup.height - 12;
    tooltip.style.left = `${clamp(left, 0, Math.max(0, rect.width - popup.width))}px`;
    tooltip.style.top = `${clamp(top, 0, Math.max(0, rect.height - popup.height))}px`;
  }

  function refresh() {
    let next;
    try {
      next = JSON.parse(root.dataset.akFrame);
    } catch {
      return;
    }
    cancel();
    const from = displayed ?? initialChartFrame(next);
    const duration = target ? next.update_ms : next.entry_ms;
    target = next;
    if (next.interactive && next.marks.length) {
      plot.tabIndex = 0;
      plot.setAttribute("aria-description", "Use arrow keys to inspect chart values.");
    } else {
      plot.removeAttribute("tabindex");
      plot.removeAttribute("aria-description");
    }
    const interpolate = chartTransition(from, next, isLine);
    draw(duration && motion.matches ? from : next);
    root.toggleAttribute("data-ak-enhanced", true);
    cancel = tween(duration, (t) => draw(interpolate(t)), () => {});
    inspect();
  }

  plot.addEventListener("pointermove", (event) => {
    if (event.pointerType === "touch") return;
    pointer = { x: event.clientX, y: event.clientY, touch: false };
    inspect();
  }, events);
  plot.addEventListener("pointerleave", (event) => {
    if (event.pointerType !== "touch") { pointer = null; inspect(); }
  }, events);
  plot.addEventListener("pointerdown", (event) => {
    if (event.pointerType !== "touch" || !target?.interactive) return;
    pointer = pointer?.touch ? null : { x: event.clientX, y: event.clientY, touch: true };
    inspect();
  }, events);
  plot.addEventListener("pointercancel", () => { pointer = null; inspect(); }, events);
  document.addEventListener("pointerdown", (event) => {
    if (pointer?.touch && !plot.contains(event.target)) { pointer = null; inspect(); }
  }, events);
  plot.addEventListener("focus", () => {
    if (plot.matches(":focus-visible")) {
      pointer = null;
      keyboardIndex = 0;
      inspect();
    }
  }, events);
  plot.addEventListener("blur", () => { keyboardIndex = null; pointer = null; hide(); }, events);
  plot.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      keyboardIndex = null;
      pointer = null;
      hide();
      return;
    }
    if (!target?.interactive || !target.marks.length) return;
    const index = keyboardIndex ?? 0;
    const next = { ArrowLeft: index - 1, ArrowRight: index + 1, Home: 0, End: target.marks.length - 1 }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    keyboardIndex = clamp(next, 0, target.marks.length - 1);
    pointer = null;
    inspect();
  }, events);
  const observer = new MutationObserver(refresh);
  observer.observe(root, { attributes: true, attributeFilter: ["data-ak-frame"] });
  const resize = new ResizeObserver(inspect);
  resize.observe(plot);
  refresh();
  return () => {
    controller.abort();
    observer.disconnect();
    resize.disconnect();
    cancel();
    series.replaceChildren();
    annotations.replaceChildren();
    plot.removeAttribute("tabindex");
    plot.removeAttribute("aria-description");
    root.removeAttribute("data-ak-enhanced");
    hide();
  };
}

function enhanceCounter(root) {
  const digits = root.querySelector("[data-ak-counter-digits]");
  if (!digits) return;
  let cells = [];
  let target = root.dataset.number;
  let previous = 0;
  let cancel = () => {};
  const digitMs = Number(root.dataset.digitMs);
  const digit = (value) => /^[0-9]$/.test(value);

  function show(text, up, animate) {
    const characters = Array.from(text).reverse();
    while (cells.length > characters.length) cells.pop().node.remove();
    for (const [index, value] of characters.entries()) {
      let cell = cells[index];
      if (!cell) {
        const node = document.createElement("span");
        node.className = "ak-counter-cell";
        digits.prepend(node);
        cell = { node };
        cells.push(cell);
      }
      if (cell.value === value) continue;
      const old = cell.node.lastElementChild;
      const roll = animate && digitMs > 0 && motion.matches && digit(value) && digit(cell.value)
        && typeof cell.node.animate === "function";
      const next = document.createElement("span");
      next.textContent = value;
      if (roll) {
        const { transform, opacity } = getComputedStyle(old);
        const current = { transform, opacity };
        cell.animation?.cancel();
        cell.node.replaceChildren(old, next);
        old.className = "ak-counter-out";
        const distance = up ? "100%" : "-100%";
        const opposite = up ? "-100%" : "100%";
        const timing = { duration: digitMs, easing: "cubic-bezier(.2,.75,.25,1)" };
        old.animate([current, { transform: `translateY(${opposite})`, opacity: 0 }], timing)
          .onfinish = () => old.remove();
        cell.animation = next.animate([{ transform: `translateY(${distance})`, opacity: 0 }, { transform: "translateY(0)", opacity: 1 }], timing);
      } else {
        cell.animation?.cancel();
        cell.node.replaceChildren(next);
      }
      cell.value = value;
    }
  }

  function format(value) {
    const decimals = Number(root.dataset.decimals);
    const [integer, fraction] = Math.abs(value).toFixed(decimals).split(".");
    const padded = integer.padStart(Number(root.dataset.minDigits), "0");
    const grouping = root.dataset.grouping;
    const grouped = grouping ? padded.replace(/\B(?=(\d{3})+(?!\d))/g, () => grouping) : padded;
    const sign = value < 0 && Number(`${integer}.${fraction ?? "0"}`) !== 0 ? "−" : "";
    return sign + grouped + (fraction ? root.dataset.decimal + fraction : "");
  }

  const raw = Number(root.dataset.value);
  const entry = Number(root.dataset.entryMs);
  if (entry && motion.matches && Number.isFinite(raw) && Math.abs(raw) < 1e21) {
    show(root.dataset.zero, raw >= 0, false);
    let lastPaint = 0;
    cancel = tween(entry, (progress, time) => {
      if (time === 1 || (time - lastPaint) * entry < 55) return;
      lastPaint = time;
      previous = raw * progress;
      show(format(previous), raw >= 0, true);
    }, () => {
      previous = raw;
      show(target, raw >= 0, false);
    }, (time) => time === 1 ? 1 : 1 - 2 ** (-8 * time));
  } else {
    previous = raw;
    show(target, true, false);
  }
  root.toggleAttribute("data-ak-enhanced", true);

  const observer = new MutationObserver(() => {
    const current = Number(root.dataset.value);
    if (root.dataset.number !== target) {
      cancel();
      target = root.dataset.number;
      show(target, !Number.isFinite(previous) || current >= previous, true);
      previous = current;
    }
  });
  observer.observe(root, { attributes: true, attributeFilter: ["data-number", "data-value"] });
  return () => {
    observer.disconnect();
    cancel();
    cells = [];
    digits.replaceChildren();
    root.removeAttribute("data-ak-enhanced");
  };
}

function pickerDrag(nav, itemAt, preview, events) {
  let gesture;
  function stop() {
    if (!gesture) return;
    const { id, controller } = gesture;
    gesture = null;
    controller.abort();
    if (nav.hasPointerCapture(id)) nav.releasePointerCapture(id);
  }
  nav.addEventListener("dragstart", (event) => event.preventDefault(), events);
  nav.addEventListener("pointerdown", (down) => {
    if (gesture || down.button !== 0 || down.pointerType !== "mouse" || !itemAt(down)) return;
    const controller = new AbortController();
    const listeners = { signal: controller.signal, capture: true };
    const id = down.pointerId;
    gesture = { id, controller, dragging: false };
    window.addEventListener("pointermove", (event) => {
      if (event.pointerId !== id) return;
      if (!gesture.dragging) {
        if (Math.hypot(event.clientX - down.clientX, event.clientY - down.clientY) < 4) return;
        gesture.dragging = true;
        nav.setPointerCapture(id);
      }
      preview(itemAt(event));
    }, listeners);
    window.addEventListener("pointerup", (event) => {
      if (event.pointerId !== id) return;
      if (gesture.dragging) {
        const item = itemAt(event);
        const input = item?.querySelector("input");
        if (input) {
          input.focus({ preventScroll: true });
          input.click();
        }
        preview(item);
      }
      // Keep capture through pointerup so a drag cannot activate the starting label.
      controller.abort();
      gesture = null;
    }, listeners);
    const cancel = (event) => {
      if (event.type !== "blur" && event.pointerId !== id) return;
      if (gesture.dragging) preview(null);
      stop();
    };
    window.addEventListener("pointercancel", cancel, listeners);
    nav.addEventListener("lostpointercapture", cancel, listeners);
    window.addEventListener("blur", cancel, listeners);
  }, events);
  return stop;
}

function enhanceNav(nav) {
  const underline = nav.dataset.akNav === "underline";
  const picker = nav.dataset.akNav === "picker";
  const itemSelector = "[data-ak-nav-item]";
  const items = () => Array.from(nav.querySelectorAll(picker
    ? `:scope > ${itemSelector}` : `:scope > ul > li > ${itemSelector}`));
  const available = (item) => item && (!picker || !item.querySelector("input:disabled"));
  const controller = new AbortController();
  const events = { signal: controller.signal };
  let pointed, focused, previous;
  let resetFrame;
  let stopDrag;
  const resize = new ResizeObserver(place);
  resize.observe(nav);

  function place() {
    const links = items();
    const current = links.find((link) => picker ? link.querySelector("input:checked")
      : link.getAttribute("aria-current") === "page");
    const target = [pointed, focused, current].find((item) => available(item) && links.includes(item));
    const hadTarget = Boolean(previous);
    const moved = target !== previous;
    previous = target;
    nav.toggleAttribute("data-ak-nav-at-current", Boolean(target && target === current));
    nav.toggleAttribute("data-ak-nav-visible", Boolean(target));
    if (!target) return;
    if (picker) nav.style.setProperty("--ak-nav-target-color", target.style.getPropertyValue("--ak-picker-color"));
    const box = target.getBoundingClientRect();
    const container = nav.getBoundingClientRect();
    nav.style.setProperty("--ak-nav-x", `${box.left - container.left - nav.clientLeft + nav.scrollLeft}px`);
    nav.style.setProperty("--ak-nav-y", `${(underline ? box.bottom : box.top) - container.top - nav.clientTop + nav.scrollTop}px`);
    nav.style.setProperty("--ak-nav-w", `${box.width}px`);
    nav.style.setProperty("--ak-nav-h", `${box.height}px`);
    if (moved) nav.toggleAttribute("data-ak-nav-enter", !hadTarget);
  }

  let observed = [];
  const observer = new MutationObserver(() => {
    const links = items();
    if (links.length !== observed.length || links.some((link, index) => link !== observed[index])) {
      for (const link of observed) resize.unobserve(link);
      for (const link of links) resize.observe(link);
      observed = links;
    }
    place();
  });
  observer.observe(nav, {
    attributes: true, attributeFilter: picker ? ["checked", "disabled"] : ["aria-current"],
    childList: true, subtree: true,
  });
  if (picker) {
    nav.addEventListener("change", place, events);
    if (nav.dataset.dragSelect === "true") {
      stopDrag = pickerDrag(nav, (event) => {
        const item = document.elementFromPoint(event.clientX, event.clientY)?.closest(itemSelector);
        return item?.parentElement === nav && available(item) ? item : null;
      }, (item) => {
        pointed = item;
        place();
      }, events);
    }
    const fieldset = nav.closest("fieldset");
    observer.observe(fieldset, { attributes: true, attributeFilter: ["disabled"] });
    fieldset.form?.addEventListener("reset", () => {
      cancelAnimationFrame(resetFrame);
      resetFrame = requestAnimationFrame(place);
    }, events);
  }
  for (const link of items()) {
    resize.observe(link);
    observed.push(link);
  }
  nav.addEventListener("pointerover", (event) => {
    if (event.pointerType === "touch" || nav.dataset.followHover !== "true") return;
    const link = event.target.closest(itemSelector);
    const next = available(link) ? link : null;
    if (link && next !== pointed) {
      pointed = next;
      place();
    }
  }, events);
  nav.addEventListener("pointerleave", () => { pointed = null; place(); }, events);
  nav.addEventListener("focusin", (event) => {
    focused = event.target.matches(":focus-visible") ? event.target.closest(itemSelector) : null;
    if (picker && focused) pointed = null;
    place();
  }, events);
  nav.addEventListener("focusout", () => { focused = null; place(); }, events);
  nav.toggleAttribute("data-ak-enhanced", true);
  place();
  return () => {
    stopDrag?.();
    controller.abort();
    cancelAnimationFrame(resetFrame);
    resize.disconnect();
    observer.disconnect();
    for (const name of ["data-ak-enhanced", "data-ak-nav-visible", "data-ak-nav-enter", "data-ak-nav-at-current"]) {
      nav.removeAttribute(name);
    }
  };
}

function enhanceLog(root) {
  const content = root.querySelector("[data-ak-log-content]");
  const duration = Number(root.dataset.akLog);
  if (!content || !duration || !root.animate) return;
  let naturalHeight = content.getBoundingClientRect().height;
  let animation;
  function stop() {
    animation?.cancel();
    animation = undefined;
    root.removeAttribute("data-ak-log-resizing");
  }
  const resize = new ResizeObserver(() => {
    const next = content.getBoundingClientRect().height;
    if (Math.abs(next - naturalHeight) < 0.5) return;
    const from = animation ? root.getBoundingClientRect().height : naturalHeight;
    naturalHeight = next;
    stop();
    if (!motion.matches || Math.abs(next - from) < 0.5) return;
    root.setAttribute("data-ak-log-resizing", "");
    animation = root.animate({ height: [`${from}px`, `${next}px`] }, {
      duration, easing: "cubic-bezier(.2,.7,.2,1)",
    });
    animation.onfinish = stop;
  });
  resize.observe(content);
  motion.addEventListener("change", stop);
  return () => {
    resize.disconnect();
    motion.removeEventListener("change", stop);
    stop();
  };
}

function enhanceSpinner(root) {
  const arc = root.querySelector("[data-ak-spinner-arc]");
  if (!arc?.animate) return;
  const { duration, frames } = JSON.parse(root.dataset.akSpinner);
  if (!duration) return;
  const keyframes = frames.map(({ ms, degrees, easing }) => ({
    offset: ms / duration, transform: `rotate(${degrees}deg)`, easing,
  }));
  let animation;
  function sync() {
    if (!motion.matches) {
      animation?.cancel();
      animation = undefined;
      return;
    }
    animation ??= arc.animate(keyframes, { duration, iterations: Infinity });
    if (root.hasAttribute("data-ak-spinner-paused")) {
      if (animation.playState !== "paused") animation.pause();
    } else if (animation.playState !== "running") {
      animation.play();
    }
  }
  const observer = new MutationObserver(sync);
  observer.observe(root, { attributes: true, attributeFilter: ["data-ak-spinner-paused"] });
  motion.addEventListener("change", sync);
  sync();
  return () => {
    observer.disconnect();
    motion.removeEventListener("change", sync);
    animation?.cancel();
  };
}

const selector = "[data-ak-chart], [data-ak-counter], [data-ak-nav], [data-ak-log], [data-ak-spinner]";
const mounted = new WeakMap();

function mount(root) {
  if (mounted.has(root)) return;
  const clean = root.hasAttribute("data-ak-chart") ? enhanceChart(root)
    : root.hasAttribute("data-ak-counter") ? enhanceCounter(root)
    : root.hasAttribute("data-ak-log") ? enhanceLog(root)
    : root.hasAttribute("data-ak-spinner") ? enhanceSpinner(root)
    : enhanceNav(root);
  if (clean) mounted.set(root, clean);
}

function visit(node, callback) {
  if (node.nodeType !== Node.ELEMENT_NODE) return;
  if (node.matches(selector)) callback(node);
  node.querySelectorAll(selector).forEach(callback);
}

const tree = new MutationObserver((records) => {
  for (const record of records) {
    if (record.target.nodeType === Node.ELEMENT_NODE && record.target.closest("[data-ak-owned]")) continue;
    for (const node of record.removedNodes) visit(node, (root) => {
      if (root.isConnected) return;
      mounted.get(root)?.();
      mounted.delete(root);
    });
    for (const node of record.addedNodes) visit(node, (root) => {
      if (root.isConnected) mount(root);
    });
  }
});
tree.observe(document.documentElement, { childList: true, subtree: true });
document.querySelectorAll(selector).forEach(mount);

// Apply a fresh server-rendered figure without discarding its browser-owned series and pointer state.
export function updateChart(current, next) {
  if (current === next || !current?.matches?.("figure[data-ak-chart]")
    || !next?.matches?.("figure[data-ak-chart]") || current.dataset.akChart !== next.dataset.akChart
    || !next.hasAttribute("data-ak-frame")) return false;

  const shared = [
    ".ak-chart-y-axis", ".ak-chart-x-axis", ".ak-chart-grid", "[data-ak-static]", "[data-ak-static-annotations]", ".ak-chart-empty",
  ].map((selector) => [current.querySelector(selector), next.querySelector(selector)]);
  const plot = current.querySelector("[data-ak-plot]");
  const nextPlot = next.querySelector("[data-ak-plot]");
  if (!current.querySelector(".ak-chart-layout") || !plot || !nextPlot || shared.some(([oldPart, newPart]) => !oldPart || !newPart)) return false;

  for (const [oldPart, newPart] of shared) oldPart.replaceWith(newPart.cloneNode(true));
  const optional = [
    ["figcaption", ".ak-chart-layout", "before"],
    [".ak-chart-y-title", ".ak-chart-y-axis", "before"],
    [".ak-chart-x-title", ".ak-chart-x-axis", "after"],
    [".ak-chart-data", ".ak-chart-layout", "after"],
  ];
  for (const [selector, sibling, direction] of optional) {
    const oldPart = current.querySelector(selector);
    const newPart = next.querySelector(selector)?.cloneNode(true);
    if (newPart && oldPart) {
      const focused = oldPart.contains(document.activeElement);
      if (selector === ".ak-chart-data") newPart.open = oldPart.open;
      oldPart.replaceWith(newPart);
      if (focused) newPart.querySelector("summary")?.focus({ preventScroll: true });
    } else if (newPart) {
      current.querySelector(sibling)[direction](newPart);
    } else {
      oldPart?.remove();
    }
  }
  for (const name of ["class", "aria-label", "style", "data-ak-frame"]) {
    if (next.hasAttribute(name)) current.setAttribute(name, next.getAttribute(name));
    else current.removeAttribute(name);
  }
  plot.setAttribute("aria-label", nextPlot.getAttribute("aria-label") ?? "");
  return true;
}

// Thin bridge between the page and the Rust planner compiled to WebAssembly.
// All maths, drawing and HTML for the tools is produced in Rust; this file only
// runs the application shell (panels, theme) and forwards events.
(function () {
  "use strict";
  var wasm = null;
  var enc = new TextEncoder();
  var dec = new TextDecoder();
  var app = document.querySelector(".app");
  var root = document.documentElement;
  var small = function () { return window.innerWidth <= 900; };

  // ---------- application shell ----------
  function saveUi() {
    try {
      localStorage.setItem("pwp-ui", JSON.stringify({ l: !root.classList.contains("no-left"), r: !root.classList.contains("no-right") }));
    } catch (e) {}
  }
  function togglePanel(side) {
    if (small()) {
      var cls = "open-" + side, other = side === "left" ? "open-right" : "open-left";
      app.classList.remove(other);
      app.classList.toggle(cls);
    } else {
      root.classList.toggle("no-" + side);
      saveUi();
      setTimeout(function () { window.dispatchEvent(new Event("resize")); }, 30);
    }
  }
  document.addEventListener("click", function (e) {
    var b = e.target.closest("[data-ui]");
    if (!b) return;
    var what = b.getAttribute("data-ui");
    if (what === "left" || what === "right") togglePanel(what);
    else if (what === "close") app.classList.remove("open-left", "open-right");
    else if (what === "shortcuts") {
      var dlg = document.getElementById("kbd"); if (dlg && dlg.showModal) dlg.showModal();
    } else if (what === "grid") {
      var gc = document.getElementById("lp-grid");
      if (gc) { gc.checked = !gc.checked; gc.dispatchEvent(new Event("change", { bubbles: true })); }
    } else if (what === "collapse" || what === "expand") {
      document.querySelectorAll("details.sec").forEach(function (d) { d.open = what === "expand"; });
      saveSecs();
    } else if (what === "theme") {
      var next = root.getAttribute("data-theme") === "light" ? "dark" : "light";
      root.setAttribute("data-theme", next);
      try { localStorage.setItem("pwp-theme", next); } catch (err) {}
    }
  });
  // ---------- menu bar ----------
  var bars = document.querySelectorAll(".menubar details");
  var closeMenus = function (except) { bars.forEach(function (d) { if (d !== except) d.open = false; }); };
  bars.forEach(function (d) {
    d.addEventListener("toggle", function () { if (d.open) closeMenus(d); });
    d.querySelector("summary").addEventListener("mouseenter", function () {
      var any = false; bars.forEach(function (o) { if (o.open && o !== d) any = true; });
      if (any) d.open = true;
    });
  });
  document.addEventListener("click", function (e) {
    if (e.target.closest(".menubar .mi")) { closeMenus(null); return; }
    if (!e.target.closest(".menubar")) closeMenus(null);
  });

  // ---------- planning steps (Wall, Pictures, Layout, Hang) ----------
  var stepKey = "pwp-step" + location.pathname;
  function setStep(n, save) {
    var body = document.querySelector(".flow-body");
    if (!body) return;
    body.setAttribute("data-active", String(n));
    document.querySelectorAll(".flow-s").forEach(function (b) {
      var on = b.getAttribute("data-goto") === String(n);
      b.classList.toggle("on", on);
      b.setAttribute("aria-current", on ? "step" : "false");
    });
    var sc = body.closest(".side-scroll"); if (sc) sc.scrollTop = 0;
    if (save) { try { localStorage.setItem(stepKey, String(n)); } catch (e) {} }
  }
  document.addEventListener("click", function (e) {
    var g = e.target.closest("[data-goto]");
    if (!g) return;
    var n = g.getAttribute("data-goto");
    setStep(n, true);
    if (small() && !g.closest(".side-left")) { app.classList.remove("open-right"); app.classList.add("open-left"); }
    else if (!small() && root.classList.contains("no-left")) togglePanel("left");
  });
  try { var st0 = localStorage.getItem(stepKey); if (st0) setStep(String(Math.min(4, parseInt(st0, 10) || 1)), false); } catch (e) {}
  document.addEventListener("click", function (e) {
    var am = e.target.closest(".appmenu .am-b");
    if (am) { var d = am.closest("details"); if (d) d.open = false; }
  });

  // ---------- collapsible panel sections (remembered per page) ----------
  var secKey = "pwp-sec" + location.pathname;
  function saveSecs() {
    var shut = [];
    document.querySelectorAll("details.sec").forEach(function (d) { if (!d.open) shut.push(d.querySelector("summary").textContent.trim()); });
    try { localStorage.setItem(secKey, JSON.stringify(shut)); } catch (e) {}
  }
  try {
    var shut0 = JSON.parse(localStorage.getItem(secKey) || "[]");
    document.querySelectorAll("details.sec").forEach(function (d) {
      if (shut0.indexOf(d.querySelector("summary").textContent.trim()) >= 0) d.open = false;
    });
  } catch (e) {}
  document.querySelectorAll("details.sec").forEach(function (d) { d.addEventListener("toggle", saveSecs); });

  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape") { app.classList.remove("open-left", "open-right"); closeMenus(null); }
  });

  // ---------- wasm ----------
  function call(tool, params) {
    if (!wasm) return;
    var lines = [tool];
    for (var k in params) if (Object.prototype.hasOwnProperty.call(params, k)) {
      lines.push(k + "=" + String(params[k]).replace(/\n/g, " "));
    }
    var bytes = enc.encode(lines.join("\n"));
    var ptr = wasm.input_buffer(bytes.length);
    new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
    var len = wasm.call();
    var out = wasm.output_ptr();
    var text = dec.decode(new Uint8Array(wasm.memory.buffer, out, len).slice());
    apply(text, tool);
  }

  function apply(text, tool) {
    var parts = text.split("\x1e");
    for (var i = 0; i < parts.length; i++) {
      var p = parts[i];
      if (!p) continue;
      var cut = p.indexOf("\x1f");
      var t = p.slice(0, cut), v = p.slice(cut + 1);
      if (t.charAt(0) === "=") {
        var el = document.getElementById(t.slice(1));
        if (el && (document.activeElement !== el || el.type === "hidden")) el.value = v;
      } else if (t.charAt(0) === "!") {
        action(t.slice(1), v, tool);
      } else {
        var node = document.getElementById(t);
        if (node) node.innerHTML = v;
      }
    }
    // a field the engine just opened for typing (renaming a wall tab)
    var af = document.querySelector("[data-autofocus]");
    if (af) { af.removeAttribute("data-autofocus"); af.focus(); if (af.select) af.select(); }
  }

  // in the Mac app (Tauri) files go through the native Save box and printable
  // sheets open in the default browser
  var desktop = window.__TAURI__ && window.__TAURI__.core ? window.__TAURI__.core : null;
  if (desktop) {
    // inside the Mac app: the native menu bar replaces the page menu, and the
    // website-only parts (articles, links to web pages) are left out
    root.classList.add("in-app");
    var appPages = ["/", "/layout-planner", "/staircase", "/templates"];
    document.addEventListener("click", function (e) {
      var a = e.target.closest("a[href]");
      if (!a) return;
      var href = a.getAttribute("href");
      if (/^https?:/.test(href)) { e.preventDefault(); return; }
      var path = href.split("#")[0].replace(/\/index\.html$/, "").replace(/\/$/, "") || "/";
      if (href.charAt(0) === "/" && appPages.indexOf(path) < 0) e.preventDefault();
    }, true);
    window.__pwpMenu = function (id) {
      var cut = id.indexOf(":"), kind = id.slice(0, cut), what = id.slice(cut + 1);
      if (kind === "go") { location.href = what; return; }
      if (kind === "plan" && what === "addpics") { var ad = document.getElementById("lp-adddir"); if (ad) ad.click(); return; }
      // run the same command as the page's own buttons
      var b = document.createElement("button");
      b.type = "button"; b.hidden = true;
      b.setAttribute(kind === "plan" ? "data-cmd" : kind === "ui" ? "data-ui" : "data-zoom", what);
      app.appendChild(b); b.click(); b.remove();
    };
  }

  function desktopSave(name, text) {
    desktop.invoke("save_file", { name: name, contents: text }).catch(function (e) { window.alert("Could not save: " + e); });
  }

  function action(name, v, tool) {
    if (desktop && name === "download") {
      var dc = v.indexOf("\x1d");
      desktopSave(v.slice(0, dc), v.slice(dc + 1));
    } else if (desktop && name === "print") {
      desktop.invoke("open_sheet", { name: "picture-wall-sheet.html", html: v }).catch(function (e) { window.alert("Could not open the sheet: " + e); });
    } else if (name === "download") {
      var c = v.indexOf("\x1d");
      var blob = new Blob([v.slice(c + 1)], { type: "text/plain" });
      var a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = v.slice(0, c);
      document.body.appendChild(a); a.click(); a.remove();
      setTimeout(function () { URL.revokeObjectURL(a.href); }, 2000);
    } else if (name === "copy") {
      copy(v);
    } else if (name === "autosave") {
      // the page's current plan, kept so switching pages or reloading never loses it
      var key = storeKey() + "-auto";
      try { localStorage.setItem(key, v); } catch (e) {
        // no room for the pictures: keep the plan without them
        try { localStorage.setItem(key, v.replace(/,"image":"data:[^"]*"/g, "").replace(/,"photo":\{"data":"data:[^"]*"[^}]*\}/g, "")); } catch (e2) {}
      }
    } else if (name === "store") {
      try { localStorage.setItem(storeKey(), v); } catch (e) { window.alert("This browser has no room left to save the pictures with the plan. Use File > Export project file instead; it keeps everything."); }
    } else if (name === "print") {
      var w = window.open("", "_blank");
      if (w) { w.document.open(); w.document.write(v); w.document.close(); }
    } else if (name === "units") {
      document.querySelectorAll(".uw").forEach(function (n) { n.textContent = v; });
    } else if (name === "toggle") {
      var kv = v.split(":");
      document.querySelectorAll('[data-toggle="' + kv[0] + '"] button').forEach(function (b) {
        var on = b.getAttribute("data-arg") === kv[1];
        b.classList.toggle("on", on);
        b.setAttribute("aria-pressed", on ? "true" : "false");
      });
    } else if (name === "check") {
      var kv2 = v.split(":"), cb = document.getElementById(kv2[0]);
      if (cb) cb.checked = kv2[1] === "1";
    } else if (name === "focus") {
      var f = document.getElementById(v); if (f) f.focus();
    }
  }

  function storeKey() {
    return document.getElementById("sc-rise") ? "picture-wall-stair" : "picture-wall-plan";
  }

  function copy(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).catch(function () { fallbackCopy(text); });
    } else fallbackCopy(text);
  }
  function fallbackCopy(text) {
    var ta = document.createElement("textarea");
    ta.value = text; document.body.appendChild(ta); ta.select();
    try { document.execCommand("copy"); } catch (e) {}
    ta.remove();
  }
  function flash(b, text) {
    var old = b.getAttribute("data-label") || b.innerHTML;
    b.setAttribute("data-label", old);
    b.textContent = text;
    setTimeout(function () { b.innerHTML = old; }, 1400);
  }
  function readFile(file, asText, done) {
    var r = new FileReader();
    r.onload = function () { done(r.result); };
    if (asText) r.readAsText(file); else r.readAsDataURL(file);
  }

  // Room for a drawing: width of its box, height of the visible workspace.
  function stageSize(box, chrome) {
    var work = document.querySelector(".work");
    var w = box ? box.clientWidth : 0;
    var h = work ? work.clientHeight - chrome : 0;
    return { w: Math.max(0, Math.round(w)), h: Math.max(160, Math.round(h)) };
  }

  // ---------- form tools (templates) ----------
  function formParams(root, changed) {
    var p = { _changed: changed || "" };
    var box = root.querySelector(".tpc-prev");
    if (box) {
      var s = stageSize(box, 0);
      if (s.w) p.pxw = s.w;
    }
    root.querySelectorAll("input[name],select[name]").forEach(function (el) {
      if (el.type === "checkbox") p[el.name] = el.checked ? "1" : "0";
      else if (el.type !== "file") p[el.name] = el.value;
    });
    return p;
  }

  function bindForm(root) {
    var tool = root.getAttribute("data-tool");
    var handler = function (e) {
      var t = e.target;
      if (!t.name) return;
      if (e.type === "input" && (t.tagName === "SELECT" || t.type === "checkbox")) return;
      call(tool, formParams(root, t.name));
    };
    root.addEventListener("input", handler);
    root.addEventListener("change", handler);
    root.addEventListener("click", function (e) {
      var b = e.target.closest("[data-cmd]");
      if (!b || !root.contains(b)) return;
      var cmd = b.getAttribute("data-cmd");
      if (cmd === "print") {
        if (desktop) {
          // print the page from the browser, with its own styles inlined
          var css = [].map.call(document.styleSheets, function (s) { try { return [].map.call(s.cssRules, function (r) { return r.cssText; }).join("\n"); } catch (e) { return ""; } }).join("\n");
          var page = "<!doctype html><html data-theme=\"light\"><head><meta charset=\"utf-8\"><title>Picture hanging plan</title><style>" + css + "</style></head><body>" + (document.querySelector(".work") || document.body).innerHTML + "<script>setTimeout(function(){print()},400)<\/script></body></html>";
          desktop.invoke("open_sheet", { name: "picture-hanging-plan.html", html: page });
        } else window.print();
        return;
      }
      var p = formParams(root, "");
      p._cmd = cmd;
      call(tool, p);
      if (cmd === "copy") flash(b, "Copied");
    });
    var redraw = function () { call(tool, formParams(root, "resize")); };
    redraw();
    var t0 = null;
    window.addEventListener("resize", function () { clearTimeout(t0); t0 = setTimeout(redraw, 120); });
  }

  // ---------- layout planner ----------
  function bindPlanner(root) {
    var dragging = false, box = null, selTool = false;
    var st = document.getElementById("lp-seltool");
    // the engine says in the status bar which tool is on and how to leave it
    var setSelTool = function (on) {
      if (on === selTool) return;
      selTool = on;
      if (st) st.setAttribute("aria-pressed", on ? "true" : "false");
      app.classList.toggle("seltool", on);
      plan({ cmd: "tool", arg: on ? "select" : "off" });
    };
    if (st) st.addEventListener("click", function () { if (!selTool) setMeasTool(false); setSelTool(!selTool); });
    // measuring tool: the engine snaps the ends and draws the line
    var measTool = false, measDrag = false;
    var mt = document.getElementById("lp-meastool");
    var setMeasTool = function (on) {
      if (on === measTool) return;
      measTool = on;
      if (mt) mt.setAttribute("aria-pressed", on ? "true" : "false");
      app.classList.toggle("meastool", on);
      if (on) { setSelTool(false); plan({ cmd: "tool", arg: "measure" }); } else plan({ cmd: "mclear" });
    };
    if (mt) mt.addEventListener("click", function () { setMeasTool(!measTool); });

    // pictures are made smaller before they are kept, so projects stay light
    function shrink(dataUrl, max, done) {
      var im = new Image();
      im.onload = function () {
        var w = im.naturalWidth, h = im.naturalHeight, k = Math.min(1, max / Math.max(w, h));
        var c = document.createElement("canvas");
        c.width = Math.max(1, Math.round(w * k)); c.height = Math.max(1, Math.round(h * k));
        c.getContext("2d").drawImage(im, 0, 0, c.width, c.height);
        var out = dataUrl;
        try { out = c.toDataURL("image/jpeg", 0.82); } catch (e) {}
        done(out, h ? w / h : 0);
      };
      im.onerror = function () { done(dataUrl, 0); };
      im.src = dataUrl;
    }
    // several pictures at once (a folder, or a multiple selection), sized later
    function addPictures(files) {
      var list = [].filter.call(files || [], function (f) { return /^image\//.test(f.type); });
      list.sort(function (a, b) { return a.name.localeCompare(b.name); });
      if (!list.length) return;
      var i = 0;
      var next = function () {
        var f = list[i];
        readFile(f, false, function (d) {
          shrink(d, 600, function (small, aspect) {
            i++;
            plan({ cmd: "addimg", data: small, aspect: aspect || 0.75, name: f.name.replace(/\.[^.]+$/, ""), last: i === list.length ? "1" : "0" });
            if (i < list.length) next();
          });
        });
      };
      next();
    }
    [["lp-adddir", "lp-dirfile"], ["lp-addimgs", "lp-imgsfile"]].forEach(function (pair) {
      var btn = document.getElementById(pair[0]), inp = document.getElementById(pair[1]);
      if (!btn || !inp) return;
      btn.addEventListener("click", function () { inp.value = ""; inp.click(); });
      inp.addEventListener("change", function () { addPictures(inp.files); });
    });
    var canvas = document.getElementById("lp-canvas");
    var wrap = document.querySelector(".canvas-wrap");
    var toolbar = document.querySelector(".toolbar");
    // zoom: the wall is redrawn at the new size, so lines and labels stay fine and sharp
    var zoom = 1;
    var work = document.querySelector(".work");
    var size = function () {
      var s = stageSize(wrap, (toolbar ? toolbar.offsetHeight : 0) + 48);
      return { pxw: Math.round(Math.max(200, s.w - 48) * zoom), pxh: Math.round(s.h * zoom) };
    };
    function setZoom(z, cx, cy) {
      z = Math.max(0.5, Math.min(8, z));
      if (Math.abs(z - zoom) < 1e-3) return;
      // keep the point under the pointer (or the view centre) in place
      var r = work.getBoundingClientRect();
      var px = cx == null ? r.width / 2 : cx - r.left, py = cy == null ? r.height / 2 : cy - r.top;
      var fx = (work.scrollLeft + px) / Math.max(1, work.scrollWidth), fy = (work.scrollTop + py) / Math.max(1, work.scrollHeight);
      zoom = z;
      wrap.classList.toggle("zoomed", zoom > 1.001);
      plan({ cmd: "resize" });
      work.scrollLeft = fx * work.scrollWidth - px;
      work.scrollTop = fy * work.scrollHeight - py;
      var lbl = document.getElementById("lp-zoom"); if (lbl) lbl.textContent = Math.round(zoom * 100) + "%";
    }
    app.addEventListener("click", function (e) {
      var zb = e.target.closest("[data-zoom]");
      if (!zb) return;
      var how = zb.getAttribute("data-zoom");
      setZoom(how === "in" ? zoom * 1.25 : how === "out" ? zoom / 1.25 : 1);
    });
    work.addEventListener("wheel", function (e) {
      if (!(e.ctrlKey || e.metaKey) || !e.target.closest(".canvas-wrap")) return;
      e.preventDefault();
      setZoom(zoom * (e.deltaY < 0 ? 1.12 : 1 / 1.12), e.clientX, e.clientY);
    }, { passive: false });
    var plan = function (p) {
      var s = size();
      p.pxw = s.pxw; p.pxh = s.pxh;
      var a = document.activeElement;
      var keep = a && a.classList && a.classList.contains("frb") ? a.getAttribute("data-id") : null;
      call("plan", p);
      if (keep) {
        var nb = document.querySelector('.frb[data-id="' + keep + '"]');
        if (nb) nb.focus({ preventScroll: true });
      }
    };
    var val = function (id) { var el = document.getElementById(id); return el ? el.value : ""; };
    var fitOpts = function () {
      var r = document.getElementById("af-rotate");
      var chk = function (id) { var c = document.getElementById(id); return c && c.checked ? "1" : "0"; };
      return { cmd: "autofit", style: val("af-style"), gap: val("af-gap"), rotate: r && r.checked ? "1" : "0", sym: chk("af-sym"), only: chk("af-only"), cx: val("af-cx"), cy: val("af-cy") };
    };

    function svgPoint(e) {
      var svg = document.getElementById("lp-svgel");
      if (!svg) return null;
      var pt = svg.createSVGPoint();
      pt.x = e.clientX; pt.y = e.clientY;
      var m = svg.getScreenCTM();
      return m ? pt.matrixTransform(m.inverse()) : null;
    }

    // ---- photo measuring: two clicks on the wall a known distance apart
    var measure = null;
    var mb = document.getElementById("lp-pmeasure");
    if (mb) mb.addEventListener("click", function () {
      if (!(parseFloat(val("lp-pd")) > 0)) { var pd = document.getElementById("lp-pd"); if (pd) pd.focus(); return; }
      measure = [];
      app.classList.add("measuring");
      mb.textContent = "Click the first point…";
    });
    // ---- panning (Space + drag, or middle button) and pinch zoom
    var pan = null, spaceDown = false, touches = {}, pinch = null;
    document.addEventListener("keydown", function (e) {
      var t = e.target;
      if (e.code === "Space" && !(t && (t.tagName === "INPUT" || t.tagName === "SELECT" || t.tagName === "TEXTAREA" || t.tagName === "BUTTON"))) { spaceDown = true; app.classList.add("panning"); e.preventDefault(); }
    });
    document.addEventListener("keyup", function (e) { if (e.code === "Space") { spaceDown = false; app.classList.remove("panning"); } });
    canvas.addEventListener("pointerdown", function (e) {
      if (e.pointerType === "touch") {
        touches[e.pointerId] = { x: e.clientX, y: e.clientY };
        var ids = Object.keys(touches);
        if (ids.length === 2) {
          // a second finger: stop any drag and start pinching
          if (dragging) { dragging = false; plan({ cmd: "up" }); }
          if (box) { box.el.remove(); box = null; }
          var a = touches[ids[0]], b = touches[ids[1]];
          pinch = { d: Math.hypot(a.x - b.x, a.y - b.y), z: zoom, sx: work.scrollLeft, sy: work.scrollTop, mx: (a.x + b.x) / 2, my: (a.y + b.y) / 2 };
          e.stopImmediatePropagation(); e.preventDefault();
          return;
        }
      }
      if (measure) {
        var mp = svgPoint(e);
        if (!mp) return;
        e.stopImmediatePropagation(); e.preventDefault();
        measure.push(mp);
        var st = canvas.querySelector(".lp-stage"), sr = st.getBoundingClientRect(), dot = document.createElement("span");
        dot.className = "mdot"; dot.style.left = (e.clientX - sr.left) + "px"; dot.style.top = (e.clientY - sr.top) + "px"; st.appendChild(dot);
        if (measure.length === 1) { mb.textContent = "Click the second point…"; return; }
        var m = measure; measure = null; app.classList.remove("measuring"); mb.textContent = "Measure on photo";
        plan({ cmd: "photoscale", x0: m[0].x, y0: m[0].y, x1: m[1].x, y1: m[1].y, d: val("lp-pd") });
        return;
      }
      if (spaceDown || e.button === 1) {
        e.stopImmediatePropagation(); e.preventDefault();
        pan = { x: e.clientX, y: e.clientY, sx: work.scrollLeft, sy: work.scrollTop };
        return;
      }
    }, true);
    window.addEventListener("pointermove", function (e) {
      if (e.pointerType === "touch" && touches[e.pointerId]) touches[e.pointerId] = { x: e.clientX, y: e.clientY };
      if (pinch) {
        var ids = Object.keys(touches);
        if (ids.length >= 2) {
          var a = touches[ids[0]], b = touches[ids[1]];
          var d = Math.hypot(a.x - b.x, a.y - b.y);
          if (pinch.d > 10 && Math.abs(d / pinch.d * pinch.z - zoom) > 0.05) setZoom(pinch.z * d / pinch.d, (a.x + b.x) / 2, (a.y + b.y) / 2);
        }
        e.stopImmediatePropagation();
        return;
      }
      if (pan) {
        work.scrollLeft = pan.sx - (e.clientX - pan.x);
        work.scrollTop = pan.sy - (e.clientY - pan.y);
        e.stopImmediatePropagation();
      }
    }, true);
    var endTouch = function (e) {
      if (e.pointerType === "touch") { delete touches[e.pointerId]; if (Object.keys(touches).length < 2) pinch = null; }
      if (pan) { pan = null; e.stopImmediatePropagation(); }
    };
    window.addEventListener("pointerup", endTouch, true);
    window.addEventListener("pointercancel", endTouch, true);
    canvas.addEventListener("pointerdown", function (e) {
      if (!measTool || e.button !== 0 || spaceDown || pinch) return;
      var p = svgPoint(e);
      if (!p) return;
      e.stopImmediatePropagation(); e.preventDefault();
      measDrag = true;
      plan({ cmd: "mdown", x: p.x, y: p.y });
    }, true);
    window.addEventListener("pointermove", function (e) {
      if (!measDrag) return;
      var p = svgPoint(e);
      if (p) plan({ cmd: "mmove", x: p.x, y: p.y, shift: e.shiftKey ? "1" : "0" });
    });
    window.addEventListener("pointerup", function (e) {
      if (!measDrag) return;
      measDrag = false;
      var p = svgPoint(e);
      if (p) plan({ cmd: "mup", x: p.x, y: p.y, shift: e.shiftKey ? "1" : "0" });
    });

    canvas.addEventListener("pointerdown", function (e) {
      var zb = e.target.closest(".zb"), lg = e.target.closest("[data-line]"), ab = e.target.closest(".ab, .ah, .ae");
      if (zb || lg || ab) {
        e.preventDefault();
        var zp = svgPoint(e);
        if (!zp) return;
        dragging = true;
        if (ab) plan({ cmd: "adown", arg: ab.getAttribute("data-area"), h: ab.getAttribute("data-h") || "", x: zp.x, y: zp.y });
        else if (zb) plan({ cmd: "zdown", arg: zb.getAttribute("data-zone"), x: zp.x, y: zp.y });
        else plan({ cmd: "ldown", arg: lg.getAttribute("data-line"), x: zp.x, y: zp.y });
        return;
      }
      var g = selTool ? null : e.target.closest(".frb");
      if (!g) {
        // box selection on an empty part of the wall
        var stage = e.target.closest(".lp-stage");
        var p0 = svgPoint(e);
        if (!stage || !p0) return;
        e.preventDefault();
        var r0 = stage.getBoundingClientRect();
        box = { stage: stage, x: e.clientX, y: e.clientY, p0: p0, shift: e.shiftKey, el: document.createElement("div") };
        box.el.className = "marq";
        box.el.style.left = (e.clientX - r0.left) + "px"; box.el.style.top = (e.clientY - r0.top) + "px";
        stage.appendChild(box.el);
        return;
      }
      e.preventDefault();
      var pt = svgPoint(e);
      if (!pt) return;
      dragging = true;
      g.focus({ preventScroll: true });
      plan({ cmd: "down", arg: g.getAttribute("data-id"), x: pt.x, y: pt.y, shift: e.shiftKey ? "1" : "0" });
    });
    window.addEventListener("pointermove", function (e) {
      if (box) {
        var r = box.stage.getBoundingClientRect();
        var x0 = Math.min(box.x, e.clientX) - r.left, y0 = Math.min(box.y, e.clientY) - r.top;
        box.el.style.left = x0 + "px"; box.el.style.top = y0 + "px";
        box.el.style.width = Math.abs(e.clientX - box.x) + "px"; box.el.style.height = Math.abs(e.clientY - box.y) + "px";
        return;
      }
      if (!dragging) return;
      var pt = svgPoint(e);
      if (pt) plan({ cmd: "move", x: pt.x, y: pt.y, alt: e.altKey ? "1" : "0" });
    });
    window.addEventListener("pointerup", function (e) {
      if (box) {
        var b = box; box = null;
        b.el.remove();
        var p1 = svgPoint(e);
        if (!p1) return;
        if (Math.abs(e.clientX - b.x) + Math.abs(e.clientY - b.y) < 4) { if (!b.shift) plan({ cmd: "selnone" }); return; }
        plan({ cmd: "boxsel", x0: b.p0.x, y0: b.p0.y, x1: p1.x, y1: p1.y, shift: b.shift ? "1" : "0" });
        return;
      }
      if (!dragging) return;
      dragging = false;
      plan({ cmd: "up" });
    });

    // keyboard: arrows nudge, R turns, D duplicates, L locks, Del deletes, F auto-fits, Ctrl+Z undo
    document.addEventListener("keydown", function (e) {
      var t = e.target;
      var typing = t && (t.tagName === "INPUT" || t.tagName === "SELECT" || t.tagName === "TEXTAREA");
      if (typing) return;
      var k = e.key;
      if ((e.ctrlKey || e.metaKey) && (k === "z" || k === "Z")) { e.preventDefault(); plan({ cmd: e.shiftKey ? "redo" : "undo" }); return; }
      if ((e.ctrlKey || e.metaKey) && (k === "y" || k === "Y")) { e.preventDefault(); plan({ cmd: "redo" }); return; }
      if ((e.ctrlKey || e.metaKey) && (k === "a" || k === "A")) { e.preventDefault(); plan({ cmd: "selall" }); return; }
      if ((e.ctrlKey || e.metaKey) && (k === "g" || k === "G")) { e.preventDefault(); plan({ cmd: e.shiftKey ? "ungroup" : "group" }); return; }
      if (k === "Escape") { if (measTool) setMeasTool(false); else if (selTool) setSelTool(false); else plan({ cmd: "selnone" }); return; }
      if (/^[1-4]$/.test(k) && !e.ctrlKey && !e.metaKey && !e.altKey) { setStep(k, true); return; }
      if ((k === "+" || k === "=") && !e.ctrlKey && !e.metaKey) { e.preventDefault(); setZoom(zoom * 1.25); return; }
      if ((k === "-" || k === "_") && !e.ctrlKey && !e.metaKey) { e.preventDefault(); setZoom(zoom / 1.25); return; }
      if (k === "0" && !e.ctrlKey && !e.metaKey) { e.preventDefault(); setZoom(1); return; }
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      if (/^Arrow/.test(k)) { e.preventDefault(); plan({ cmd: "key", arg: k, shift: e.shiftKey ? "1" : "0" }); }
      else if (k === "Delete" || k === "Backspace") { e.preventDefault(); plan({ cmd: "del" }); }
      else if (k === "r" || k === "R") plan({ cmd: "rotate" });
      else if (k === "d" || k === "D") plan({ cmd: "dup" });
      else if (k === "l" || k === "L") plan({ cmd: "lock" });
      else if (k === "f" || k === "F") plan(fitOpts());
      else if (k === "s" || k === "S") { if (!selTool) setMeasTool(false); setSelTool(!selTool); }
      else if (k === "m" || k === "M") setMeasTool(!measTool);
      else if (k === "?") { var dlg = document.getElementById("kbd"); if (dlg && dlg.showModal) dlg.showModal(); }
    });

    var pick = function (id, asText, cb) {
      var inp = document.getElementById(id);
      inp.onchange = function () { if (inp.files && inp.files[0]) readFile(inp.files[0], asText, cb); inp.value = ""; };
      inp.click();
    };

    app.addEventListener("click", function (e) {
      var b = e.target.closest("[data-cmd]");
      if (!b) return;
      var cmd = b.getAttribute("data-cmd");
      var arg = b.getAttribute("data-arg") || "";
      if (cmd === "addcustom") return plan({ cmd: cmd, w: val("lp-cw"), h: val("lp-ch"), n: val("lp-qty") || "1" });
      if (cmd === "addzone") return plan({ cmd: cmd, arg: val("lp-zkind"), w: val("lp-zw"), h: val("lp-zh"), c: val("lp-zc") });
      if (cmd === "autofit") { var fo = fitOpts(); if (b.hasAttribute("data-only")) fo.only = "1"; return plan(fo); }
      if (cmd === "segments") return plan({ cmd: cmd, start: val("ar-start"), n: val("ar-n"), edges: val("ar-edges"), edge: val("ar-edge") });
      if (cmd === "linear") return plan({ cmd: "linear", datum: val("sc-datum"), spacing: val("sc-spacing"), offset: val("sc-offset") });
      if (cmd === "addline") return plan({ cmd: "addline", arg: val("lp-lk"), value: val("lp-lv"), label: val("lp-ll") });
      if (cmd === "imgpick") return pick("lp-imgfile", false, function (d) { shrink(d, 800, function (small) { plan({ cmd: "img", data: small }); }); });
      if (cmd === "photo") return pick("lp-photofile", false, function (d) {
        shrink(d, 1600, function (small, aspect) { plan({ cmd: "photo", data: small, aspect: aspect || "" }); });
      });
      if (cmd === "import") return pick("lp-importfile", true, function (d) { plan({ cmd: "import", data: d }); });
      if (cmd === "load") {
        var s = null;
        try { s = localStorage.getItem(storeKey()); } catch (err) {}
        return plan({ cmd: "load", data: s || "" });
      }
      plan({ cmd: cmd, arg: arg, shift: e.shiftKey ? "1" : "0" });
      if (cmd === "copy") flash(b, "Copied");
      if (cmd === "save") flash(b, "Saved");
    });

    // wall tabs: double-click to rename; Enter or clicking away keeps the name, Esc the old one.
    // The first click redraws the tabs, so the click count is used, not "dblclick".
    app.addEventListener("click", function (e) {
      if (e.detail === 2 && e.target.closest('.wt [data-cmd="wsel"]')) plan({ cmd: "wrename" });
    });
    app.addEventListener("keydown", function (e) {
      var t = e.target;
      if (t.id !== "lp-wtname") return;
      if (e.key === "Escape") { t.value = t.defaultValue; t.blur(); }
      else if (e.key === "Enter") t.blur();
    });
    app.addEventListener("focusout", function (e) {
      if (e.target.id === "lp-wtname") plan({ cmd: "wname", value: e.target.value });
    });

    app.addEventListener("change", function (e) {
      var t = e.target;
      if (t.id === "lp-std") { if (t.value) plan({ cmd: "addstd", arg: t.value, n: val("lp-qty") || "1" }); t.value = ""; return; }
      if (t.hasAttribute("data-fid")) return plan({ cmd: "fedit", arg: t.getAttribute("data-fid"), name: t.getAttribute("data-ff"), value: t.value });
      if (t.id === "lp-wname") return plan({ cmd: "wname", value: t.value });
      if (t.id === "lp-wtname") return;
      if (t.id === "lp-phx" || t.id === "lp-phy") return plan({ cmd: "photopos", x: val("lp-phx"), y: val("lp-phy") });
      if (t.id === "lp-ww" || t.id === "lp-wh" || t.id === "lp-unit") return plan({ cmd: "wall", ww: val("lp-ww"), wh: val("lp-wh"), unit: val("lp-unit") });
      if (t.id === "lp-grid") return plan({ cmd: "grid", arg: t.checked ? "1" : "0" });
      if (/^lim-/.test(t.id)) { var lc = document.getElementById("lim-on"); return plan({ cmd: "limit", on: lc && lc.checked ? "1" : "0", h: val("lim-h"), ref: val("lim-ref") }); }
      if (/^sc-(rise|run|steps|dir|land|nw|[wnltk][123])$/.test(t.id)) {
        var sp = { cmd: "stair", rise: val("sc-rise"), run: val("sc-run"), steps: val("sc-steps"), dir: val("sc-dir"), land: val("sc-land"), nw: val("sc-nw") || "1" };
        ["w1", "w2", "w3", "n2", "n3", "l2", "l3", "t2", "t3", "k2", "k3"].forEach(function (k) { var el = document.getElementById("sc-" + k); if (el) sp[k] = el.value; });
        return plan(sp);
      }
      if (t.hasAttribute("data-af")) return plan({ cmd: "area", arg: t.getAttribute("data-area"), name: t.getAttribute("data-af"), value: t.value });
      if (t.hasAttribute("data-zf")) return plan({ cmd: "zone", arg: t.getAttribute("data-zone"), name: t.getAttribute("data-zf"), value: t.value });
      if (/^sc-rail/.test(t.id)) { var rc = document.getElementById("sc-rail"); return plan({ cmd: "rail", on: rc && rc.checked ? "1" : "0", height: val("sc-rail-h"), clear: val("sc-rail-c") }); }
      if (/^sc-(datum|spacing|offset)$/.test(t.id)) return plan({ cmd: "linear", datum: val("sc-datum"), spacing: val("sc-spacing"), offset: val("sc-offset") });
      if (t.id === "lp-snap") return plan({ cmd: "snap", value: t.value });
      var f = t.getAttribute("data-f");
      if (f) plan({ cmd: "field", name: f, value: t.type === "checkbox" ? (t.checked ? "1" : "0") : t.value });
    });
    app.addEventListener("input", function (e) {
      var t = e.target;
      var f = t.getAttribute("data-f");
      if (f && t.tagName === "INPUT" && t.type !== "checkbox" && (f === "label" || (t.value !== "" && !isNaN(parseFloat(t.value))))) {
        plan({ cmd: "field", name: f, value: t.value });
      }
    });

    var h = location.hash.slice(1);
    var init = { cmd: "init", scene: document.getElementById("sc-rise") ? "stair" : "plan" };
    if (h.indexOf("t=") === 0) init.tpl = h.slice(2);
    else {
      var auto = null;
      try { auto = localStorage.getItem(storeKey() + "-auto"); } catch (e) {}
      if (auto) { init.data = auto; init.restored = "1"; }
    }
    plan(init);
    var t1 = null, last = JSON.stringify(size());
    window.addEventListener("resize", function () {
      clearTimeout(t1);
      t1 = setTimeout(function () { var now = JSON.stringify(size()); if (now !== last) { last = now; plan({ cmd: "resize" }); } }, 120);
    });
  }

  function start() {
    var root = document.querySelector("[data-tool]");
    if (!root) return;
    if (root.getAttribute("data-tool") === "plan") bindPlanner(root);
    else bindForm(root);
  }

  if (document.querySelector("[data-tool]") && window.WebAssembly) {
    // the build stamps its version on the page, so a new engine is never taken from the cache
    var bv = document.querySelector('meta[name="pwp-build"]');
    var url = "/planner.wasm" + (bv ? "?v=" + bv.getAttribute("content") : "");
    var go = function (res) { wasm = res.instance.exports; start(); };
    var slow = function () { fetch(url).then(function (r) { return r.arrayBuffer(); }).then(function (b) { return WebAssembly.instantiate(b, {}); }).then(go); };
    if (WebAssembly.instantiateStreaming) WebAssembly.instantiateStreaming(fetch(url), {}).then(go).catch(slow);
    else slow();
  }
})();

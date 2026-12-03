import { useEffect, useRef, useState } from "react";
import { useStore } from "../store.ts";
import { engine } from "../../audio/AudioEngine.ts";
import { BEAT_SOUNDS, BEAT_PRESETS, formatBeat, parseBeat, type Airstream } from "../../wasm/engine.ts";
import { Keys, MidiButton } from "./Keys.tsx";
import { ActionBar, PrimaryButton } from "./ActionBar.tsx";
import { Menu } from "./Controls.tsx";
import { Chip, Screen } from "./Screen.tsx";
import { EncoderPages } from "./Encoder.tsx";
import { Spectrogram } from "./Spectrogram.tsx";
import type { InfoFn, SlotsFn } from "./AnatomyView.tsx";
import { V } from "../colors.ts";

const AIR: Record<Airstream, string> = {
  pulmonic: "Kilégzés",
  ejective: "Gégedugattyú",
  click: "Nyelvszívás",
  ingressive: "Belégzés",
  voiced: "Hang",
};

/** the engine's beat sounds (keyed by their notation symbol), as shown; the engine's English is the fallback */
const SOUND_HU: Record<string, { name: string; hint: string }> = {
  "B": { name: "Lábdob", hint: "Az ajkak felpattannak az emelkedő gége által sűrített levegőn" },
  "t": { name: "Lábcin", hint: "Nyelvhegy-elengedés rövid sziszegésbe" },
  "tss": { name: "Nyitott cin", hint: "A lábcin csengve hagyva, hosszú sziszegésként" },
  "Pf": { name: "Pergődob", hint: "Az ajkak felpattannak, majd az alsó ajak a fogaknak sziszeg" },
  "K": { name: "Peremütés", hint: "A nyelvhát felpattan a gége által sűrített levegőn" },
  "^K": { name: "Szívópergő", hint: "Éles belégzés a nyelvhát mellett" },
  "!": { name: "Csettintés", hint: "A nyelv zsebet zár le, kiüregeli, és pattan" },
  "P!": { name: "Ajakpukkanás", hint: "Zárt ajkak, leeső állkapocs, kipattanó ajkak" },
  "kch": { name: "Crash", hint: "Nyelvhát-elengedés hosszú, kerek sziszegésbe" },
  "m": { name: "Dúdolás", hint: "Az orron át dúdolt basszushang" },
};
const soundName = (s: { id: string; name: string }) => SOUND_HU[s.id]?.name ?? s.name;
const soundHint = (s: { id: string; hint: string }) => SOUND_HU[s.id]?.hint ?? s.hint;

/** the engine's pattern names, as shown (the option values stay the engine's names) */
const PRESET_HU: Record<string, string> = {
  "Four on the floor": "Egyenes lábdob",
  "Rimshot shuffle": "Peremütéses shuffle",
  "Inward snare": "Belégzős pergő",
  "Clicks and pops": "Csettintések",
  "Hum bass": "Dúdolt basszus",
};

const NOTE = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
const noteName = (m: number) => `${NOTE[((m % 12) + 12) % 12]}${Math.floor(m / 12) - 1}`;

/** Step under the playhead, polled from telemetry (re-renders only when it changes). */
export function useBeatStep(): number {
  const [step, setStep] = useState(-1);
  useEffect(() => {
    let raf = 0;
    const loop = () => {
      const s = engine.latest?.beatStep ?? -1;
      setStep((prev) => (prev === s ? prev : s));
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, []);
  return step;
}

/** Beatbox's readouts under the chin: the articulators a mouth drum uses */
export const beatSlots: SlotsFn = (_m, a, f) => [
  { label: "Állkapocs", value: a.jaw.toFixed(1), unit: "cm", color: V.red },
  { label: "Ajkak", value: a.lipAp < 0.05 ? "Zárva" : a.lipWidth < 0.55 ? "Kerek" : "Nyitva", color: V.pink },
  { label: "Gége", value: `${a.larynx >= 0 ? "+" : ""}${a.larynx.toFixed(1)}`, unit: "cm", color: V.green },
  { label: "Lágy szájpad", value: f.velumPort > 0.02 ? "Nyitva" : "Zárva", color: V.white },
];
/** the big symbol owns the top right, so nothing else is written there */
export const beatInfo: InfoFn = () => [];

function Pads() {
  const beatHit = useStore((s) => s.beatHit);
  const [lit, setLit] = useState<string | null>(null);
  const timer = useRef(0);
  const hit = (id: string) => {
    beatHit(id);
    setLit(id);
    clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setLit(null), 160);
  };
  const hitRef = useRef(hit);
  hitRef.current = hit;
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.repeat || e.metaKey || e.ctrlKey || e.altKey) return;
      const t = e.target as HTMLElement;
      if (t && t.tagName === "SELECT") return;
      if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA") && (t as HTMLInputElement).type !== "range" && (t as HTMLInputElement).type !== "checkbox") return;
      const i = "1234567890".indexOf(e.key);
      if (i >= 0 && i < BEAT_SOUNDS.length) {
        hitRef.current(BEAT_SOUNDS[i].id);
        e.preventDefault();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  return (
    <div className="pads">
      {BEAT_SOUNDS.map((s, i) => (
        <button
          key={s.id}
          className={`pad pad-${s.role}${lit === s.id ? " lit" : ""}`}
          onPointerDown={() => hit(s.id)}
          onKeyDown={(e) => {
            if (e.key === "Enter" || e.key === " ") {
              e.preventDefault();
              hit(s.id);
            }
          }}
          title={soundHint(s)}
          aria-label={`${soundName(s)}: ${soundHint(s)}. Billentyű: ${(i + 1) % 10}`}
        >
          <span className="pad-sym">{s.id}</span>
          <span className="pad-name">{soundName(s)}</span>
          <span className="pad-air">{AIR[s.airstream]}</span>
          <span className="pad-key" aria-hidden="true">
            {(i + 1) % 10}
          </span>
        </button>
      ))}
    </div>
  );
}

function Sequencer() {
  const beat = useStore((s) => s.beat);
  const toggle = useStore((s) => s.toggleBeatStep);
  const now = useBeatStep();
  return (
    <div className="seq-grid" style={{ "--steps": beat.steps.length } as React.CSSProperties} role="grid" aria-label="Ütemminta: lépésenként egy hang">
      {BEAT_SOUNDS.map((s) => (
        <div className="seq-row" role="row" key={s.id}>
          <span className="seq-label" role="rowheader">
            <b>{s.id}</b> {soundName(s)}
          </span>
          {beat.steps.map((st, i) => {
            const on = st?.id === s.id;
            return (
              <button
                key={i}
                role="gridcell"
                className={`cell${on ? " on" : ""}${i === now ? " now" : ""}${i % 4 === 0 ? " downbeat" : ""}`}
                onClick={() => toggle(i, s.id)}
                aria-pressed={on}
                aria-label={`${soundName(s)}, ${i + 1}. lépés`}
              >
                {on && s.id === "m" && st?.note !== undefined ? <span className="cell-note">{noteName(st.note)}</span> : null}
              </button>
            );
          })}
        </div>
      ))}
    </div>
  );
}

/** Beatbox's main button: play or stop the beat; the pattern and the close-mic effect beside it. */
function BeatActions() {
  const playing = useStore((s) => s.beat.playing);
  const preset = useStore((s) => s.beat.preset);
  const setPlaying = useStore((s) => s.setBeatPlaying);
  const loadPreset = useStore((s) => s.loadBeatPreset);
  const mic = useStore((s) => s.mic);
  const setMic = useStore((s) => s.setMic);
  const press = () => setPlaying(!playing);
  return (
    <ActionBar label="Ütem" onSpace={press}>
      <PrimaryButton label="Ütem indítása" playing={playing} onClick={press} />
      <Menu
        label="Minta"
        value={preset ?? ""}
        options={[...(preset ? [] : [{ value: "", label: "Saját ütem", disabled: true }]), ...BEAT_PRESETS.map((p) => ({ value: p.name, label: PRESET_HU[p.name] ?? p.name }))]}
        onChange={(name) => loadPreset(name)}
      />
      {/* an effect on the sound, not the microphone: "Close mic" read as "shut the mic" */}
      <Chip on={mic} onClick={() => setMic(!mic)} title="Közelmikrofon-effekt: a szájhoz tartott mikrofon basszusa, jelenléte és tömörítése">
        Mikrofon FX
      </Chip>
    </ActionBar>
  );
}

function Transport() {
  const beat = useStore((s) => s.beat);
  const setTempo = useStore((s) => s.setBeatTempo);
  const setSteps = useStore((s) => s.setBeatSteps);
  const [text, setText] = useState(() => formatBeat(beat.steps));
  const editing = useRef(false);
  useEffect(() => {
    if (!editing.current) setText(formatBeat(beat.steps));
  }, [beat.steps]);
  return (
    <div className="transport">
      <div className="transport-encoders">
        <EncoderPages
          label="Lejátszás"
          columns={2}
          pages={[
            {
              name: "Tempó",
              encoders: [
                { label: "Tempó", value: beat.bpm, min: 60, max: 180, onChange: (v) => setTempo({ bpm: Math.round(v) }), format: (v) => ({ value: String(Math.round(v)), unit: "bpm" }) },
                { label: "Swing", value: beat.swing, min: 0, max: 0.6, onChange: (v) => setTempo({ swing: v }), format: (v) => ({ value: String(Math.round(v * 100)), unit: "%" }) },
              ],
            },
          ]}
        />
      </div>
      <label className="sbn">
        <span className="dim">Ütem szövegként</span>
        <input
          value={text}
          title="B lábdob, t lábcin, Pf pergődob, K peremütés, ^K belégzős pergő, ! csettintés, m dúdolás (m:43 a hangját adja meg), . szünet"
          placeholder="B . t . | Pf . t ."
          spellCheck={false}
          onFocus={() => (editing.current = true)}
          onBlur={() => {
            editing.current = false;
            setText(formatBeat(beat.steps));
          }}
          onChange={(e) => {
            setText(e.target.value);
            const steps = parseBeat(e.target.value);
            if (steps.length) setSteps(steps);
          }}
        />
      </label>
    </div>
  );
}

/** Beatbox mode's right column: the beat button, the step sequencer, the waterfall, the pads, tempo and the beat as text, the keys (hum bass). */
export function BeatboxRight() {
  return (
    <div className="right right-beatbox">
      <BeatActions />
      <Screen className="s-seq" title="Lépésszekvenszer">
        <Sequencer />
      </Screen>
      <Screen className="s-wf" title="Spektrogram">
        <Spectrogram />
      </Screen>
      <Screen className="s-pads" title="Padek">
        <Pads />
      </Screen>
      <Screen className="s-transport" title="Tempó">
        <Transport />
      </Screen>
      {/* the keys hum a bass note under the beat */}
      <Screen className="s-keys s-keys-compact" title="Basszus" tools={<MidiButton />}>
        <Keys />
      </Screen>
    </div>
  );
}

/** The sound being made, in big outlined letters over the face, fading after each hit. */
export function BeatOverlay() {
  const steps = useStore((s) => s.beat.steps);
  const playing = useStore((s) => s.beat.playing);
  const now = useBeatStep();
  const cell = now >= 0 ? steps[now] : null;
  if (!playing || !cell) return null;
  const s = BEAT_SOUNDS.find((x) => x.id === cell.id);
  return (
    <div className="beat-overlay" data-layout="overlay" aria-hidden="true" key={now}>
      <span className="beat-sym">{cell.id}</span>
      <span className="beat-name">{s && soundName(s)}</span>
      {s && <span className="beat-air">{AIR[s.airstream]}</span>}
      <span className="beat-step">
        Lépés {String(now + 1).padStart(2, "0")} / {steps.length}
      </span>
    </div>
  );
}

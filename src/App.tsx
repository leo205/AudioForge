import { useEffect, useRef, useState } from "react";
import {
  AudioLines,
  CheckCircle2,
  ChevronDown,
  CircleHelp,
  Clipboard,
  FileUp,
  Folder,
  Link2,
  LoaderCircle,
  ShieldCheck,
  SlidersHorizontal,
  X,
} from "lucide-react";
import {
  api,
  message,
  qualities,
  defaultQuality,
  type Entry,
  type Format,
  type Source,
} from "./services/api";
import { History } from "./components/History";
import { SourcePreview } from "./components/SourcePreview";
import { Wave } from "./components/Wave";
function Picker({
  label,
  options,
  value,
  change,
}: {
  label: string;
  options: string[];
  value: string;
  change: (v: string) => void;
}) {
  return (
    <label className="block">
      {label}
      <span className="control mt-2">
        {label === "Format" ? <AudioLines /> : <SlidersHorizontal />}
        <select
          aria-label={label}
          value={value}
          onChange={(e) => change(e.target.value)}
        >
          {options.map((o) => (
            <option key={o}>{o}</option>
          ))}
        </select>
        <ChevronDown className="ml-auto" />
      </span>
    </label>
  );
}
export default function App() {
  const [url, setUrl] = useState(""),
    [source, setSource] = useState<Source>();
  const [format, setFormat] = useState<Format>("MP3"),
    [quality, setQuality] = useState(qualities.MP3[0]);
  const [directory, setDirectory] = useState(""),
    [entries, setEntries] = useState<Entry[]>([]);
  const [error, setError] = useState(""),
    [status, setStatus] = useState(""),
    [done, setDone] = useState("");
  const [pending, setPending] = useState(false),
    [active, setActive] = useState(false),
    [stopping, setStopping] = useState(false);
  const [percent, setPercent] = useState<number | null>(0);
  const manuallyChosen = useRef(false),
    job = useRef(0),
    help = useRef<HTMLDialogElement>(null),
    input = useRef<HTMLInputElement>(null);
  const report = (e: unknown) => setError(message(e));
  const reset = () => {
    setError("");
    setDone("");
    setStatus("");
  };
  const refresh = async () => {
    try {
      setEntries(await api.history());
    } catch (e) {
      report(e);
    }
  };
  useEffect(() => {
    api.defaults().then(setDirectory).catch(report);
    void refresh();
    const subscription = api.progress((event) => {
      if (job.current === event.job) setPercent(event.percent);
    });
    subscription.catch(report);
    return () => {
      void subscription.then((unlisten) => unlisten()).catch(() => {});
    };
  }, []);
  async function load(fn: () => Promise<void>) {
    reset();
    setPending(true);
    try {
      await fn();
    } catch (e) {
      report(e);
    } finally {
      setPending(false);
    }
  }
  const attach = () =>
    load(async () => {
      const file = await api.select(source?.url);
      if (file) {
        setSource(file);
        if (!manuallyChosen.current) setQuality(defaultQuality(format, file));
      }
    });
  const preview = (value: string) =>
    load(async () => {
      if (!value.trim()) {
        input.current?.focus();
        throw "Paste a YouTube or SoundCloud link, or import a local file.";
      }
      setSource(await api.preview(value.trim()));
    });
  async function convert() {
    if (!source?.filename) {
      if (!source) return preview(url);
      return report("Attach an authorized file to continue.");
    }
    reset();
    setActive(true);
    setPercent(0);
    try {
      const result = await api.convert(++job.current, format, quality);
      setDone(result.path);
      if (result.warning) report(result.warning);
    } catch (e) {
      if (e === "Conversion cancelled.") setStatus(e);
      else report(e);
    } finally {
      setActive(false);
      setStopping(false);
      await refresh();
    }
  }
  async function cancel() {
    setStopping(true);
    try {
      await api.cancel(job.current);
    } catch (e) {
      report(e);
      setStopping(false);
    }
  }
  return (
    <main className="mx-auto">
      <header className="flex items-center">
        <img width="36" height="36" src="/audioforge.svg" alt="" />
        <span className="brand">AudioForge</span>
        <div className="ml-auto flex gap-2 items-center privacy">
          <ShieldCheck size={16} />
          Local processing
        </div>
        <button
          className="icon"
          aria-label="Help"
          onClick={() => help.current?.showModal()}
        >
          <CircleHelp size={20} />
        </button>
      </header>
      <section className="panel">
        <Wave />
        <h1>Audio converter</h1>
        <p className="subtitle">
          Import a file or start with a supported link.
        </p>
        <fieldset disabled={pending || active}>
          {source ? (
            <SourcePreview
              source={source}
              attach={attach}
              clear={() => {
                setSource(undefined);
                setUrl("");
                if (!manuallyChosen.current) setQuality(defaultQuality(format));
                reset();
              }}
              report={report}
            />
          ) : (
            <>
              <label htmlFor="url">Media source</label>
              <div className="sourceRow flex gap-3 items-center mt-2">
                <div className="control min-w-0 flex-1">
                  <Link2 />
                  <input
                    id="url"
                    ref={input}
                    type="url"
                    placeholder="YouTube or SoundCloud URL"
                    value={url}
                    onChange={(e) => {
                      reset();
                      setUrl(e.target.value);
                    }}
                    onKeyDown={(e) => {
                      if (e.key === "Enter") void preview(url);
                    }}
                  />
                  {url ? (
                    <button
                      className="icon"
                      aria-label="Clear link"
                      onClick={() => {
                        setUrl("");
                        reset();
                      }}
                    >
                      <X size={17} />
                    </button>
                  ) : (
                    <button
                      className="paste"
                      onClick={() =>
                        load(async () => setUrl((await api.clipboard()).trim()))
                      }
                    >
                      <Clipboard size={14} />
                      Paste
                    </button>
                  )}
                </div>
                <span className="or">or</span>
                <button className="secondary" onClick={attach}>
                  <FileUp size={17} />
                  Import file
                </button>
              </div>
            </>
          )}
          <div className="grid grid-cols-2 gap-4 settings">
            <Picker
              label="Format"
              options={Object.keys(qualities)}
              value={format}
              change={(v) => {
                reset();
                setFormat(v as Format);
                manuallyChosen.current = false;
                setQuality(defaultQuality(v as Format, source));
              }}
            />
            <Picker
              label={
                format === "WAV"
                  ? "Bit depth"
                  : format === "FLAC"
                    ? "Compression"
                    : "Quality"
              }
              options={qualities[format]}
              value={quality}
              change={(v) => {
                reset();
                manuallyChosen.current = true;
                setQuality(v);
              }}
            />
          </div>
          <div className="output">
            <label htmlFor="browse">Output folder</label>
            <div className="control mt-2">
              <Folder />
              <span className="path truncate flex-1" title={directory}>
                {directory || "Choose a destination"}
              </span>
              <button
                id="browse"
                className="browse"
                onClick={() =>
                  load(async () => {
                    const dir = await api.browse();
                    if (dir) setDirectory(dir);
                  })
                }
              >
                Browse
              </button>
            </div>
          </div>
          {!active && (
            <button
              className="primary"
              disabled={!!source && !source.filename}
              onClick={convert}
            >
              {pending ? (
                <>
                  <LoaderCircle className="animate-spin" size={20} />
                  Loading…
                </>
              ) : url.trim() && !source ? (
                <>
                  <Link2 size={19} />
                  Check link
                </>
              ) : (
                <>
                  <AudioLines size={21} strokeWidth={2.4} />
                  Convert to {format}
                </>
              )}
            </button>
          )}
        </fieldset>
        {active && (
          <div className="progress flex items-center gap-5">
            <div className="flex-1">
              <div className="flex justify-between">
                <strong>
                  {stopping ? "Cancelling…" : `Converting to ${format}…`}
                </strong>
                {percent !== null && <span>{percent}%</span>}
              </div>
              <progress
                aria-label="Conversion progress"
                value={percent ?? undefined}
                max="100"
              />
            </div>
            <button className="secondary" disabled={stopping} onClick={cancel}>
              Cancel
            </button>
          </div>
        )}
        <div aria-live="polite">
          {status && <p className="mt-3">{status}</p>}
          {done && (
            <div className="success flex items-center gap-2 mt-4">
              <CheckCircle2 size={17} />
              <strong className="flex-1 truncate" title={done}>
                Saved {done.split(/[\\/]/).pop()}
              </strong>
              <button onClick={() => api.folder().catch(report)}>
                Open folder
              </button>
            </div>
          )}
        </div>
        {error && (
          <div className="error flex items-center gap-3 mt-4" role="alert">
            <span className="flex-1">{error}</span>
            <button onClick={() => setError("")} aria-label="Dismiss error">
              <X size={16} />
            </button>
          </div>
        )}
      </section>
      <History entries={entries} refresh={refresh} report={report} />
      <dialog ref={help} aria-label="About AudioForge">
        <div className="flex items-center justify-between">
          <h2>Using AudioForge</h2>
          <button
            className="icon"
            onClick={() => help.current?.close()}
            aria-label="Close"
          >
            <X size={18} />
          </button>
        </div>
        <p>
          Import a local file, or check a public link and attach the file
          obtained through the official download option. Only convert media you
          own or have permission to use.
        </p>
        <p>
          Link previews contact the provider. Files stay on your device.
          AudioForge saves the first audio track and keeps history locally.
        </p>
        <p>
          Higher bitrates cannot restore lost detail. WAV and FLAC are lossless
          formats. FLAC compression changes file size and encoding time.
        </p>
      </dialog>
    </main>
  );
}

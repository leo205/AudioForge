import { FileAudio2, FolderOpen, History as Clock, Trash2 } from "lucide-react";
import { useState } from "react";
import { api, type Entry } from "../services/api";
type Props = {
  entries: Entry[];
  refresh: () => Promise<void>;
  report: (error: unknown) => void;
};
export function History({ entries, refresh, report }: Props) {
  const [confirm, setConfirm] = useState(false);
  async function remove(id?: number) {
    setConfirm(false);
    try {
      await api.remove(id);
      await refresh();
    } catch (e) {
      report(e);
    }
  }
  return (
    <section aria-label="Conversion history" className="history">
      <div className="flex items-center justify-between gap-3">
        <h2 className="flex items-center gap-2.5">
          <Clock size={19} />
          Conversion history
        </h2>
        {entries.length > 0 && (
          <button className="textButton" onClick={() => setConfirm(true)}>
            <Trash2 size={15} />
            Clear all
          </button>
        )}
      </div>
      {confirm && (
        <div className="confirm flex items-center gap-3">
          <span className="mr-auto">
            Clear history? Your audio files will stay on disk.
          </span>
          <button onClick={() => setConfirm(false)}>Cancel</button>
          <button className="accent" onClick={() => remove()}>
            Clear
          </button>
        </div>
      )}
      {!entries.length ? (
        <div className="empty">
          <div className="emptyIcon">
            <FileAudio2 size={25} strokeWidth={1.6} />
          </div>
          <div>
            <strong>No conversions yet</strong>
            <p>Converted files will appear here.</p>
          </div>
        </div>
      ) : (
        <ul>
          {entries.map((item) => (
            <li key={item.id} className="flex items-center gap-3">
              <div className="badge">{item.format}</div>
              <div className="flex-1 min-w-0">
                <strong
                  className="block truncate"
                  title={item.path || item.url}
                >
                  {item.title}
                </strong>
                <p>
                  {item.quality} ·{" "}
                  {new Date(item.timestamp * 1000).toLocaleString(undefined, {
                    dateStyle: "medium",
                    timeStyle: "short",
                  })}{" "}
                  · {item.status}
                </p>
              </div>
              {item.path && (
                <button
                  className="icon"
                  aria-label={"Open folder for " + item.title}
                  title="Open folder"
                  onClick={() => api.folder(item.id).catch(report)}
                >
                  <FolderOpen size={18} />
                </button>
              )}
              <button
                className="icon"
                title="Remove from history"
                aria-label={"Remove " + item.title + " from history"}
                onClick={() => remove(item.id)}
              >
                <Trash2 size={17} />
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

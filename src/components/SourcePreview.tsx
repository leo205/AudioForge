import { ExternalLink, FileAudio2, FileUp, X } from "lucide-react";
import { api, type Source } from "../services/api";

function duration(seconds: number) {
  const s = Math.floor(seconds);
  return [Math.floor(s / 3600) || null, Math.floor(s / 60) % 60, s % 60]
    .filter((n) => n !== null)
    .map((n) => String(n).padStart(2, "0"))
    .join(":");
}
export function SourcePreview({
  source,
  clear,
  attach,
  report,
}: {
  source: Source;
  clear: () => void;
  attach: () => void;
  report: (e: unknown) => void;
}) {
  const youtube = source.provider === "YouTube";
  return (
    <div className="preview">
      <div className="flex items-center gap-3">
        {source.thumbnail ? (
          <img
            src={source.thumbnail}
            alt=""
            referrerPolicy="no-referrer"
            onError={(e) => (e.currentTarget.hidden = true)}
          />
        ) : (
          <FileAudio2 className="accent shrink-0" size={26} />
        )}
        <div className="min-w-0 flex-1">
          <strong className="block truncate" title={source.title}>
            {source.title}
          </strong>
          <p className="truncate">
            {[
              source.provider,
              source.filename,
              source.duration ? duration(source.duration) : null,
            ]
              .filter(Boolean)
              .join(" · ")}
          </p>
        </div>
        <button className="icon" aria-label="Remove source" onClick={clear}>
          <X size={18} />
        </button>
      </div>
      {source.url && !source.filename && (
        <>
          <p className="my-3">
            {youtube
              ? "Download your own upload in YouTube Studio under Content → Menu → Download, or attach your authorized original."
              : "On SoundCloud, sign in and choose More → Download file if the artist allows downloads. Otherwise, use an authorized original."}
          </p>
          <div className="flex gap-2">
            <button
              className="secondary"
              onClick={() => api.openSource(source.url!).catch(report)}
            >
              <ExternalLink size={16} />
              {youtube ? "Open Studio" : "Open track"}
            </button>
            <button className="secondary" onClick={attach}>
              <FileUp size={16} />
              Attach file
            </button>
          </div>
        </>
      )}
    </div>
  );
}

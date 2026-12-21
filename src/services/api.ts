import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export const qualities = {
  MP3: ["320 kbps", "256 kbps", "192 kbps", "128 kbps"],
  WAV: ["24-bit PCM", "16-bit PCM", "32-bit float"],
  FLAC: ["Level 5", "Level 8", "Level 0"],
  AAC: ["256 kbps", "192 kbps", "128 kbps", "96 kbps"],
  M4A: ["256 kbps", "192 kbps", "128 kbps", "96 kbps"],
  OGG: ["192 kbps", "256 kbps", "128 kbps", "96 kbps"],
  Opus: ["160 kbps", "192 kbps", "128 kbps", "96 kbps", "64 kbps"],
};
export type Format = keyof typeof qualities;
export type Source = {
  title: string;
  filename?: string;
  duration?: number;
  bitrate?: number;
  url?: string;
  provider?: string;
  thumbnail?: string;
};
export type Entry = {
  id: number;
  title: string;
  url?: string;
  format: Format;
  quality: string;
  path?: string;
  timestamp: number;
  status: string;
};
export type Progress = { job: number; percent: number | null };
export const api = {
  defaults: () => invoke<string>("output_directory"),
  browse: () => invoke<string | null>("select_directory"),
  clipboard: () => invoke<string>("paste_url"),
  preview: (url: string) => invoke<Source>("media_metadata", { url }),
  openSource: (url: string) => invoke<void>("open_source", { url }),
  select: (url?: string) => invoke<Source | null>("select_file", { url }),
  convert: (job: number, format: Format, quality: string) =>
    invoke<{ path: string; warning?: string }>("start_conversion", {
      job,
      format,
      quality,
    }),
  cancel: (job: number) => invoke<void>("cancel_conversion", { job }),
  history: () => invoke<Entry[]>("history"),
  remove: (id?: number) => invoke<void>("delete_history", { id }),
  folder: (id?: number) => invoke<void>("open_folder", { id }),
  progress: (fn: (event: Progress) => void) =>
    listen<Progress>("conversion-progress", (e) => fn(e.payload)),
};
export function message(error: unknown) {
  return typeof error === "string"
    ? error
    : "AudioForge could not complete this action. Please try again.";
}

// Pick the nearest MP3 preset for a known lossy stream. Manual choices take priority.
export function defaultQuality(format: Format, source?: Source) {
  const rate = source?.bitrate;
  if (format !== "MP3" || !rate) return qualities[format][0];
  return qualities.MP3.reduce((best, option) =>
    Math.abs(parseInt(option) * 1000 - rate) <
    Math.abs(parseInt(best) * 1000 - rate)
      ? option
      : best,
  );
}

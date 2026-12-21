import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join, extname } from "node:path";

const directory = "src-tauri/binaries";
mkdirSync(join(directory, "notices"), { recursive: true });
for (const tool of ["ffmpeg", "ffprobe"]) {
  const {
    path: local,
    manifest,
    platformKey,
  } = await import("@seankit/" + tool);
  const target = process.argv[2] || platformKey();
  const info = manifest.platforms[target];
  const path = process.argv[3]
    ? join(process.argv[3], info.package, info.binary)
    : local;
  if (!path)
    throw Error(
      "Missing " +
        tool +
        ". Install optional dependencies on the target machine.",
    );

  if (
    createHash("sha256").update(readFileSync(path)).digest("hex") !==
    info.binarySha256
  )
    throw Error("Unexpected checksum for " + tool);
  const dest = join(
    directory,
    tool + "-" + info.rustTargets[0] + extname(path),
  );
  copyFileSync(path, dest);
  chmodSync(dest, 0o755);
  for (const file of ["LICENSE", "BUILDINFO.json"])
    copyFileSync(
      join(dirname(path), "..", file),
      join(directory, "notices", tool + "-" + target + "-" + file),
    );
}

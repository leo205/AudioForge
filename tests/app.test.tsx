import { it, expect, vi, afterEach } from "vitest";
import { render, screen, cleanup } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { api } from "../src/services/api";
import App from "../src/App";
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});
function mount() {
  vi.spyOn(api, "defaults").mockResolvedValue("/Music");
  vi.spyOn(api, "history").mockResolvedValue([]);
  vi.spyOn(api, "progress").mockResolvedValue(() => {});
  render(<App />);
  return userEvent.setup();
}
it("defaults to MP3 and switches quality modes", async () => {
  const user = mount();
  expect((screen.getByLabelText("Quality") as HTMLSelectElement).value).toBe(
    "320 kbps",
  );
  await user.selectOptions(screen.getByLabelText("Format"), "WAV");
  expect(screen.getByLabelText("Bit depth")).toBeTruthy();
});
it("requires a file for a provider link", async () => {
  const user = mount();
  const url = "https://youtu.be/12345678901";
  vi.spyOn(api, "clipboard").mockResolvedValue(url);
  vi.spyOn(api, "preview").mockResolvedValue({
    url,
    provider: "YouTube",
    title: "Example",
  });
  await user.click(screen.getByText("Paste"));
  await user.click(await screen.findByText("Check link"));
  expect(await screen.findByText("Attach file")).toBeTruthy();
  expect(
    (screen.getByText("Convert to MP3") as HTMLButtonElement).disabled,
  ).toBe(true);
});
it("uses the source bitrate and opens a successful result", async () => {
  const user = mount();
  vi.spyOn(api, "select").mockResolvedValue({
    title: "Test",
    filename: "input.mp4",
    duration: 66,
    bitrate: 127000,
  });
  const convert = vi
    .spyOn(api, "convert")
    .mockResolvedValue({ path: "/Music/Test.mp3" });
  const folder = vi.spyOn(api, "folder").mockResolvedValue();
  await user.click(screen.getByText("Import file"));
  expect(await screen.findByText("input.mp4 · 01:06")).toBeTruthy();
  await user.click(screen.getByText("Convert to MP3"));
  expect(convert).toHaveBeenCalledWith(1, "MP3", "128 kbps");
  await user.click(await screen.findByText("Open folder"));
  expect(folder).toHaveBeenCalled();
});
it("shows progress and cancellation", async () => {
  const user = mount();
  vi.spyOn(api, "select").mockResolvedValue({
    title: "Test",
    filename: "input.wav",
  });
  let stop: (reason: string) => void = () => {};
  vi.spyOn(api, "convert").mockImplementation(
    () =>
      new Promise((_, reject) => {
        stop = reject;
      }),
  );
  vi.spyOn(api, "cancel").mockImplementation(async () =>
    stop("Conversion cancelled."),
  );
  await user.click(screen.getByText("Import file"));
  await user.click(screen.getByText("Convert to MP3"));
  expect(await screen.findByRole("progressbar")).toBeTruthy();
  await user.click(screen.getByText("Cancel"));
  expect(await screen.findByText("Conversion cancelled.")).toBeTruthy();
  expect(screen.queryByRole("progressbar")).toBeNull();
});
it("reports a failed conversion without replacing the selected file", async () => {
  const user = mount();
  vi.spyOn(api, "select").mockResolvedValue({
    title: "Take",
    filename: "input.wav",
  });
  vi.spyOn(api, "convert").mockRejectedValue("File exists.");
  await user.click(screen.getByText("Import file"));
  await user.click(screen.getByText("Convert to MP3"));
  expect((await screen.findByRole("alert")).textContent).toContain(
    "File exists.",
  );
  expect(screen.getByText("Take")).toBeTruthy();
});

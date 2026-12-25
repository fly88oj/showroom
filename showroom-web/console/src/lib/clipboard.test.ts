import { afterEach, describe, expect, it, vi } from "vitest";
import { copyText } from "@/lib/clipboard";

describe("copyText（HTTP 非安全上下文无 Clipboard API 时不抛错）", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("Clipboard API 可用：走 writeText", async () => {
    const writeText = vi.fn(async () => {});
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    expect(await copyText("abc")).toBe(true);
    expect(writeText).toHaveBeenCalledWith("abc");
  });

  it("Clipboard API 不存在（HTTP 站点）：回落 execCommand，不抛错", async () => {
    vi.stubGlobal("navigator", {});
    const orig = document.execCommand;
    let seen = "";
    document.execCommand = ((cmd: string) => {
      expect(cmd).toBe("copy");
      seen = (document.querySelector("textarea") as HTMLTextAreaElement).value;
      return true;
    }) as typeof document.execCommand;
    try {
      expect(await copyText("安装说明")).toBe(true);
      expect(seen).toBe("安装说明");
      expect(document.querySelectorAll("textarea")).toHaveLength(0);
    } finally {
      document.execCommand = orig;
    }
  });

  it("两条路都失败：返回 false", async () => {
    vi.stubGlobal("navigator", {});
    const orig = document.execCommand;
    document.execCommand = (() => false) as typeof document.execCommand;
    try {
      expect(await copyText("x")).toBe(false);
    } finally {
      document.execCommand = orig;
    }
  });
});

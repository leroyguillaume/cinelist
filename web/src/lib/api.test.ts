import { afterEach, describe, expect, it, vi } from "vitest";
import { z } from "zod";
import { ApiError, request } from "./api";
import { logger } from "./logger";

describe("request", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it("logs a request that got no response", async () => {
    const warn = vi.spyOn(logger, "warn").mockReturnValue();
    vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("Failed to fetch")));

    const result = request("GET", "/lists", z.unknown());

    await expect(result).rejects.toThrow(TypeError);
    expect(warn).toHaveBeenCalledWith("api.request_failed", {
      method: "GET",
      path: "/lists",
      error: "TypeError: Failed to fetch",
    });
  });

  it("keeps an invitation token out of the logs", async () => {
    const warn = vi.spyOn(logger, "warn").mockReturnValue();
    vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("Failed to fetch")));

    const result = request("PUT", "/invitations/s3cret/acceptance", z.unknown());

    await expect(result).rejects.toThrow(TypeError);
    expect(warn).toHaveBeenCalledWith(
      "api.request_failed",
      expect.objectContaining({ path: "/invitations/[redacted]/acceptance" }),
    );
  });

  it("logs a successful response whose body is not JSON", async () => {
    const error = vi.spyOn(logger, "error").mockReturnValue();
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response("<html>")));

    const result = request("GET", "/lists", z.unknown());

    await expect(result).rejects.toThrow(SyntaxError);
    expect(error).toHaveBeenCalledWith(
      "api.unreadable_body",
      expect.objectContaining({ method: "GET", path: "/lists", status: 200 }),
    );
  });

  it("logs an error response whose body is not JSON and still reports its status", async () => {
    const warn = vi.spyOn(logger, "warn").mockReturnValue();
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response("<html>", { status: 502 })));

    const result = request("GET", "/lists", z.unknown());

    await expect(result).rejects.toEqual(new ApiError(502, "internal"));
    expect(warn).toHaveBeenCalledWith(
      "api.unreadable_problem",
      expect.objectContaining({ method: "GET", path: "/lists", status: 502 }),
    );
  });
});

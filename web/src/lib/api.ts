import type { z } from "zod";
import { logger } from "./logger";
import { problemSchema } from "./schemas";

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly invalidFields: readonly string[];

  constructor(status: number, code: string, invalidFields: readonly string[] = []) {
    super(`API error ${status}: ${code}`);
    this.status = status;
    this.code = code;
    this.invalidFields = invalidFields;
  }
}

/** `fetch` rejects with a `TypeError` when no response came back at all. */
export function isNetworkError(error: unknown): boolean {
  return error instanceof TypeError;
}

/** Whether `error` is a request that never reached the server because the device is offline. */
export function isOfflineError(error: unknown): boolean {
  return isNetworkError(error) && !navigator.onLine;
}

type Method = "GET" | "POST" | "PUT" | "DELETE";

/** An invitation's path holds the token that activates the account. */
function loggablePath(path: string): string {
  return path.replace(/^\/invitations\/[^/]+/, "/invitations/[redacted]");
}

async function send(method: Method, path: string, body?: unknown): Promise<Response> {
  const init: RequestInit = { method, credentials: "same-origin", headers: {} };
  if (body !== undefined) {
    init.headers = { "Content-Type": "application/json" };
    init.body = JSON.stringify(body);
  }
  const target = { method, path: loggablePath(path) };
  logger.debug("api.request", target);
  const response = await fetch(`/api/v1${path}`, init).catch((error: unknown) => {
    logger.warn("api.request_failed", { ...target, error: String(error) });
    throw error;
  });
  logger.debug("api.response", { ...target, status: response.status });
  if (response.ok) {
    return response;
  }
  const problem = problemSchema.safeParse(
    await response.json().catch((error: unknown) => {
      logger.warn("api.unreadable_problem", {
        ...target,
        status: response.status,
        error: String(error),
      });
      return null;
    }),
  );
  if (!problem.success) {
    throw new ApiError(response.status, response.status >= 500 ? "internal" : "unknown");
  }
  throw new ApiError(response.status, problem.data.code, problem.data.invalidFields ?? []);
}

export async function request<T>(
  method: Method,
  path: string,
  schema: z.ZodType<T>,
  body?: unknown,
): Promise<T> {
  const response = await send(method, path, body);
  const target = { method, path: loggablePath(path), status: response.status };
  const parsed = schema.safeParse(
    await response.json().catch((error: unknown) => {
      logger.error("api.unreadable_body", { ...target, error: String(error) });
      throw error;
    }),
  );
  if (!parsed.success) {
    logger.error("api.unexpected_body", { ...target, issues: parsed.error.issues });
    throw new ApiError(response.status, "unexpected_response");
  }
  return parsed.data;
}

export async function requestEmpty(method: Method, path: string, body?: unknown): Promise<void> {
  await send(method, path, body);
}

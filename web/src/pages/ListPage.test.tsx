import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Route, Routes } from "react-router";
import { afterEach, describe, expect, it, vi } from "vitest";
import { jsonResponse, renderPage } from "../test/render";
import { ListPage } from "./ListPage";

const list = {
  id: "list-1",
  name: "Soirées ciné",
  filmCount: 1,
  filmsToAdd: 1,
  createdAt: "2026-09-27T20:00:00Z",
  participants: [{ id: "alex", name: "Alex" }],
  nextStarterId: "alex",
  activeSelection: null,
  films: [{ id: "heat", title: "Heat", addedAt: "2026-09-27T20:00:00Z" }],
};

async function renderList() {
  const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    if (init?.method === "DELETE") {
      return new Response(null, { status: 204 });
    }
    return String(input).includes("/selections")
      ? jsonResponse({ items: [], page: 1, perPage: 20, total: 0 })
      : jsonResponse(list);
  });
  vi.stubGlobal("fetch", fetchMock);
  await renderPage(
    <Routes>
      <Route path="/lists/:listId" element={<ListPage />} />
    </Routes>,
    "/lists/list-1",
  );
  await screen.findByRole("link", { name: "Heat" });
  return fetchMock;
}

async function askToRemoveHeat() {
  const fetchMock = await renderList();
  await userEvent.click(screen.getByRole("button", { name: "Retirer", hidden: true }));
  return {
    fetchMock,
    dialog: screen.getByRole("dialog", { name: "Retirer « Heat » de la liste ?" }),
  };
}

const removal = ["/api/v1/films/heat", expect.objectContaining({ method: "DELETE" })];

describe("ListPage", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("links every film to its statistics", async () => {
    await renderList();

    const link = screen.getByRole("link", { name: "Statistiques de Heat" });

    expect(link).toHaveAttribute("href", "/lists/list-1/films/heat");
  });

  it("shows a film's full title on hover", async () => {
    await renderList();

    const link = screen.getByRole("link", { name: "Heat" });

    expect(link).toHaveAttribute("title", "Heat");
  });

  it("removes a film once confirmed", async () => {
    const { fetchMock, dialog } = await askToRemoveHeat();

    await userEvent.click(within(dialog).getByRole("button", { name: "Retirer" }));

    expect(fetchMock).toHaveBeenCalledWith(...removal);
  });

  it("keeps the film when the removal is cancelled", async () => {
    const { fetchMock, dialog } = await askToRemoveHeat();

    await userEvent.click(within(dialog).getByRole("button", { name: "Annuler" }));

    expect(fetchMock).not.toHaveBeenCalledWith(...removal);
    expect(dialog).not.toBeInTheDocument();
  });

  it("gives the focus back to the film's menu when the removal is cancelled", async () => {
    const { dialog } = await askToRemoveHeat();

    await userEvent.click(within(dialog).getByRole("button", { name: "Annuler" }));

    expect(screen.getByLabelText("Options")).toHaveFocus();
  });
});

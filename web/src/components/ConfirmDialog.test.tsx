import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { renderPage } from "../test/render";
import { ConfirmDialog } from "./ConfirmDialog";

async function renderDialog(dismiss?: string) {
  const onConfirm = vi.fn();
  const onClose = vi.fn();
  await renderPage(
    <ConfirmDialog
      message="Supprimer alex ?"
      action="Supprimer"
      {...(dismiss && { dismiss })}
      onConfirm={onConfirm}
      onClose={onClose}
    />,
  );
  return { onConfirm, onClose };
}

describe("ConfirmDialog", () => {
  it("runs the action and closes when its verb is clicked", async () => {
    const { onConfirm, onClose } = await renderDialog();

    await userEvent.click(screen.getByRole("button", { name: "Supprimer" }));

    expect(onConfirm).toHaveBeenCalledOnce();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("closes without running the action when cancelled", async () => {
    const { onConfirm, onClose } = await renderDialog();

    await userEvent.click(screen.getByRole("button", { name: "Annuler" }));

    expect(onConfirm).not.toHaveBeenCalled();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("names the way out when the caller does", async () => {
    await renderDialog("Continuer");

    expect(screen.getByRole("button", { name: "Continuer" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Annuler" })).not.toBeInTheDocument();
  });
});

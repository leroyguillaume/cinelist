import { useEffect, useId, useRef } from "react";
import { useTranslation } from "react-i18next";

type ConfirmDialogProps = {
  message: string;
  /** Label of the confirm button: the verb of the action being confirmed. */
  action: string;
  /** Label of the button that backs out, when "Cancel" would be ambiguous. */
  dismiss?: string;
  onConfirm: () => void;
  onClose: () => void;
};

export function ConfirmDialog({
  message,
  action,
  dismiss,
  onConfirm,
  onClose,
}: ConfirmDialogProps) {
  const { t } = useTranslation();
  const dialog = useRef<HTMLDialogElement>(null);
  const messageId = useId();

  useEffect(() => {
    if (!dialog.current?.open) {
      dialog.current?.showModal();
    }
  }, []);

  // Closing the element, rather than unmounting it, is what makes the browser
  // give the focus back to the control that opened it.
  const close = () => dialog.current?.close();

  return (
    <dialog className="dialog" ref={dialog} aria-labelledby={messageId} onClose={onClose}>
      <p id={messageId}>{message}</p>
      <div className="dialog-actions">
        <button type="button" className="button button-outline button-small" onClick={close}>
          {dismiss ?? t("app.cancel")}
        </button>
        <button
          type="button"
          className="button button-danger button-small"
          onClick={() => {
            onConfirm();
            close();
          }}
        >
          {action}
        </button>
      </div>
    </dialog>
  );
}

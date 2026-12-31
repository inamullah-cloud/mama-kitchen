/** Creates an element. Text is never treated as HTML. */
export function element(tag, text = "", className = "") {
  const node = document.createElement(tag);
  node.textContent = text;
  node.className = className;
  return node;
}

export function showMessage(text, failed = false) {
  const box = document.querySelector("#message");
  box.textContent = text;
  box.classList.toggle("failed", failed);
  box.hidden = false;
}

export function showView(id) {
  document.querySelector("#message").hidden = true;
  for (const section of document.querySelectorAll("main > section")) {
    section.hidden = section.id !== id;
  }
  for (const button of document.querySelectorAll("[data-view]")) {
    const current = button.dataset.view === id;
    button.toggleAttribute("aria-current", current);
    if (current) button.setAttribute("aria-current", "page");
  }
}

/** Runs a form action once, showing any error inside the form. */
export function onSubmit(form, action) {
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    const buttons = [...form.querySelectorAll('[type="submit"]')];
    const error = form.querySelector(".error");
    if (buttons[0].disabled) return;
    buttons.forEach((b) => (b.disabled = true));
    error.hidden = true;
    try {
      await action(new FormData(form), event.submitter);
    } catch (problem) {
      error.textContent = String(problem.message ?? problem);
      error.hidden = false;
    } finally {
      buttons.forEach((b) => (b.disabled = false));
    }
  });
}

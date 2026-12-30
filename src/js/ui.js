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
    const button = form.querySelector('[type="submit"]');
    const error = form.querySelector(".error");
    if (button.disabled) return;
    button.disabled = true;
    error.hidden = true;
    try {
      await action(new FormData(form));
    } catch (problem) {
      error.textContent = String(problem.message ?? problem);
      error.hidden = false;
    } finally {
      button.disabled = false;
    }
  });
}

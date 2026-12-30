import { setUpProducts, showDashboard } from "./products.js";
import { showView } from "./ui.js";

for (const button of document.querySelectorAll("[data-view]")) {
  button.addEventListener("click", () => {
    const view = button.dataset.view;
    if (view === "dashboard") showDashboard();
    else showView(view);
  });
}

setUpProducts();
showDashboard();

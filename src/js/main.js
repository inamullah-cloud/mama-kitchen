import { setUpInvoices } from "./invoice.js";
import { setUpOrders, showPending } from "./orders.js";
import { setUpProducts, showDashboard } from "./products.js";
import { setUpSettings, showSettings } from "./settings.js";
import { setUpSummary, showSummary } from "./summary.js";
import { showView } from "./ui.js";

setUpInvoices();
setUpSummary();
const loaders = { dashboard: showDashboard, pending: showPending, summary: showSummary, settings: showSettings };

for (const button of document.querySelectorAll("[data-view]")) {
  button.addEventListener("click", () => {
    const view = button.dataset.view;
    if (loaders[view]) loaders[view]();
    else showView(view);
  });
}

setUpProducts();
setUpOrders();
setUpSettings();
showDashboard();

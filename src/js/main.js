import { setUpInvoices } from "./invoice.js";
import { setUpOrders, showPending } from "./orders.js";
import { setUpProducts, showDashboard } from "./products.js";
import { setUpRecords, showRecords } from "./records.js";
import { setUpSettings, showSettings } from "./settings.js";
import { setUpSummary, showSummary } from "./summary.js";
import { showView } from "./ui.js";

setUpInvoices();
setUpSummary();
setUpRecords();
const loaders = { dashboard: showDashboard, pending: showPending, summary: showSummary, records: showRecords, settings: showSettings };

for (const button of document.querySelectorAll("[data-view]")) {
  button.addEventListener("click", () => {
    const view = button.dataset.view;
    if (loaders[view]) loaders[view]();
    else showView(view);
  });
}
function updateCurrentDate() {
  const dateElement = document.getElementById("current-date");

  if (!dateElement) return;

  dateElement.textContent = new Intl.DateTimeFormat("en-PK", {
    weekday: "short",
    day: "numeric",
    month: "short",
    year: "numeric"
  }).format(new Date());
}

updateCurrentDate();
setUpProducts();
setUpOrders();
setUpSettings();
showDashboard();

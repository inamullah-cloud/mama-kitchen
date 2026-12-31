import * as api from "./api.js";
import { formatRupees } from "./money.js";
import { element, showMessage, showView } from "./ui.js";

const date = document.querySelector("#summary-date");
const rows = document.querySelector("#summary-rows");
const totals = document.querySelector("#summary-totals");
const empty = document.querySelector("#summary-empty");

/** Losses are shown with a minus sign, for example "-Rs. 100". */
const money = (paisa) => (paisa < 0 ? "-" : "") + formatRupees(Math.abs(paisa));

function tableRow(label, figures) {
  const row = element("tr");
  const cells = [
    label,
    figures.orders,
    figures.items,
    money(figures.sales),
    money(figures.expense),
    money(figures.profit),
  ];
  row.append(...cells.map((value) => element("td", value)));
  return row;
}

export async function showSummary() {
  showView("summary");
  try {
    const summary = await api.dailySummary();
    date.textContent = `Date: ${new Date(`${summary.date}T00:00`).toLocaleDateString(
      "en-PK",
      { dateStyle: "full" },
    )}`;
    rows.replaceChildren(...summary.owners.map((o) => tableRow(o.owner, o)));
    totals.replaceChildren(tableRow("Grand Total", summary.grand));
    empty.hidden = summary.owners.length > 0;
  } catch (problem) {
    showMessage(String(problem), true);
  }
}

export function setUpSummary() {
  document.querySelector("#summary-print").addEventListener("click", () => {
    document.body.dataset.print = "summary";
    window.print();
  });
}

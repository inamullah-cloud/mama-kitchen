import * as api from "./api.js";
import { formatRupees } from "./money.js";
import { printReceipt } from "./receipt.js";
import { element, onSubmit, showMessage, showView } from "./ui.js";

const rows = document.querySelector("#record-rows");
const empty = document.querySelector("#records-empty");
const dialog = document.querySelector("#restore-dialog");

const money = (paisa) =>
  paisa === null ? "" : (paisa < 0 ? "-" : "") + formatRupees(Math.abs(paisa));
const time = (utc) =>
  utc ? new Date(utc).toLocaleString("en-PK", { dateStyle: "short", timeStyle: "short" }) : "";

function recordRow(record) {
  const row = element("tr");
  const cells = [
    `#${record.orderNumber}`,
    record.status,
    time(record.createdAt),
    `${record.productName} × ${record.count}`,
    record.ownerName,
    record.customerName ?? "",
    money(record.totalSale),
    money(record.expense),
    money(record.profit),
    time(record.deliveredAt),
  ];
  row.append(...cells.map((value) => element("td", value)));
  const action = element("td", "", "action");
  if (record.status === "DELIVERED") {
    const print = element("button", "Print");
    print.addEventListener("click", () => printReceipt(record));
    action.append(print);
  }
  row.append(action);
  return row;
}

export async function showRecords() {
  showView("records");
  try {
    const records = await api.listRecords();
    rows.replaceChildren(...records.map(recordRow));
    empty.hidden = records.length > 0;
  } catch (problem) {
    showMessage(String(problem), true);
  }
}

/** Runs a button action once at a time and reports any problem. */
function onClick(selector, action) {
  const button = document.querySelector(selector);
  button.addEventListener("click", async () => {
    button.disabled = true;
    try {
      await action();
    } catch (problem) {
      showMessage(String(problem), true);
    } finally {
      button.disabled = false;
    }
  });
}

export function setUpRecords() {
  onClick("#export-csv", async () => {
    if (await api.exportCsv()) showMessage("CSV file saved.");
  });
  onClick("#save-backup", async () => {
    if (await api.saveBackup()) showMessage("Backup saved.");
  });
  onClick("#choose-backup", async () => {
    const found = await api.chooseBackup();
    if (!found) return;
    document.querySelector("#restore-details").textContent =
      `The backup has ${found.products} products and ${found.orders} orders.`;
    dialog.querySelector(".error").hidden = true;
    dialog.showModal();
  });
  onClick("#print-records", async () => {
    document.body.dataset.print = "records";
    window.print();
  });

  onSubmit(document.querySelector("#restore-form"), async () => {
    await api.restoreBackup();
    dialog.close();
    await showRecords();
    showMessage("Backup restored.");
  });
}

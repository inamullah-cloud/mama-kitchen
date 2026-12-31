import * as api from "./api.js";
import { formatRupees, toPaisa } from "./money.js";
import { printReceipt } from "./receipt.js";
import { element, onSubmit, showMessage } from "./ui.js";

const dialog = document.querySelector("#invoice-dialog");
const form = document.querySelector("#invoice-form");
const profit = document.querySelector("#invoice-profit");
let order = null;
let afterSave = null;

function showProfit() {
  const expense = toPaisa(form.elements.namedItem("expense").value);
  const value = expense === null ? null : order.totalSale - expense;
  profit.textContent =
    value === null
      ? "Profit: enter the expense"
      : `${value < 0 ? "Loss" : "Profit"}: ${formatRupees(Math.abs(value))}`;
  profit.classList.toggle("loss", value !== null && value < 0);
}

export function openInvoice(chosen, onSaved) {
  order = chosen;
  afterSave = onSaved;
  form.reset();
  form.querySelector(".error").hidden = true;
  document.querySelector("#invoice-title").textContent = `Invoice #${order.orderNumber}`;
  document.querySelector("#invoice-details").textContent =
    `${order.productName} × ${order.count} · Owner: ${order.ownerName}`;
  document.querySelector("#invoice-total").textContent =
    `Total: ${formatRupees(order.totalSale)}`;
  showProfit();
  dialog.showModal();
}

function offerReprint(receipt) {
  const button = element("button", "Print Receipt");
  button.addEventListener("click", () => printReceipt(receipt));
  document.querySelector("#message").append(" ", button);
}

export function setUpInvoices() {
  form.elements.namedItem("expense").addEventListener("input", showProfit);

  onSubmit(form, async (data, submitter) => {
    const expense = toPaisa(data.get("expense"));
    if (expense === null) throw new Error("Enter the expense, or 0 if there was none.");
    const receipt = await api.deliverOrder(order.orderNumber, expense);
    dialog.close();
    await afterSave();
    showMessage(`Invoice #${receipt.orderNumber} saved.`);
    offerReprint(receipt);
    // A short delay lets the screen update before the print window opens.
    if (submitter?.value === "print") setTimeout(() => printReceipt(receipt), 150);
  });
}

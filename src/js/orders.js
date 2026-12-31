import * as api from "./api.js";
import { openInvoice } from "./invoice.js";
import { formatRupees } from "./money.js";
import { element, onSubmit, showMessage, showView } from "./ui.js";

const dialog = document.querySelector("#order-dialog");
const form = document.querySelector("#order-form");
const total = document.querySelector("#order-total");
const sort = document.querySelector("#pending-sort");
const rows = document.querySelector("#pending-rows");
let product = null;

/** Returns the count, or null when the text is not a whole number above zero. */
function toCount(text) {
  const count = Number(text.trim());
  return /^\d+$/.test(text.trim()) && count > 0 ? count : null;
}

function showTotal() {
  const count = toCount(form.elements.namedItem("count").value);
  total.textContent = count ? `Total: ${formatRupees(product.price * count)}` : "";
}

export function openOrder(chosen) {
  product = chosen;
  form.reset();
  form.elements.namedItem("count").value = "1";
  form.querySelector(".error").hidden = true;
  document.querySelector("#order-product").textContent = product.name;
  showTotal();
  dialog.showModal();
  form.elements.namedItem("count").select();
}

const formatTime = (utc) =>
  new Date(utc).toLocaleString("en-PK", { dateStyle: "medium", timeStyle: "short" });

function orderRow(order) {
  const row = element("article", "", "row");
  const details = element("div");
  const customer = [order.customerName, order.phone, order.address]
    .filter(Boolean)
    .join(" · ");
  details.append(
    element("strong", `#${order.orderNumber} · ${order.productName} × ${order.count}`),
    element("p", `${formatRupees(order.totalSale)} · Owner: ${order.ownerName}`),
    element("p", `Booked: ${formatTime(order.createdAt)}`),
  );
  if (customer) details.append(element("p", `Customer: ${customer}`));
  if (order.notes) details.append(element("p", `Notes: ${order.notes}`));
  const deliver = element("button", "Deliver & Invoice", "primary");
  deliver.addEventListener("click", () => openInvoice(order, showPending));
  row.append(details, deliver);
  return row;
}

export async function showPending() {
  showView("pending");
  try {
    const orders = await api.listPendingOrders(sort.value === "newest");
    const empty = element("p", "No pending orders.");
    rows.replaceChildren(...(orders.length ? orders.map(orderRow) : [empty]));
  } catch (problem) {
    showMessage(String(problem), true);
  }
}

export function setUpOrders() {
  form.elements.namedItem("count").addEventListener("input", showTotal);
  sort.addEventListener("change", showPending);

  onSubmit(form, async (data) => {
    const count = toCount(data.get("count"));
    if (count === null) throw new Error("Enter a count such as 1 or 2.");
    const number = await api.bookOrder({
      productId: product.id,
      count,
      customerName: data.get("customerName"),
      phone: data.get("phone"),
      address: data.get("address"),
      notes: data.get("notes"),
    });
    dialog.close();
    showMessage(`Order #${number} booked.`);
  });
}

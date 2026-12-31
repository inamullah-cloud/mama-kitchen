import { formatRupees } from "./money.js";
import { element } from "./ui.js";

const area = document.querySelector("#receipt");

/** Fills the print-only receipt and opens the system print window. */
export function printReceipt(receipt) {
  const delivered = new Date(receipt.deliveredAt).toLocaleString("en-PK", {
    dateStyle: "medium",
    timeStyle: "short",
  });
  // Only the details that were actually entered are printed.
  const customer = [
    ["Name", receipt.customerName],
    ["Phone", receipt.phone],
    ["Address", receipt.address],
  ]
    .filter(([, value]) => value)
    .map(([label, value]) => element("p", `${label}: ${value}`, "customer"));
  area.replaceChildren(
    element("h1", "Mama Kitchen"),
    element("p", `Order #${receipt.orderNumber}`),
    element("p", delivered),
    element("hr"),
    ...(customer.length ? [...customer, element("hr")] : []),
    element("p", receipt.productName),
    element("p", `${receipt.count} × ${formatRupees(receipt.unitPrice)}`),
    element("h2", `Total: ${formatRupees(receipt.totalSale)}`),
    element("hr"),
    element("p", "Thank you!"),
  );
  document.body.dataset.print = "receipt";
  window.print();
}

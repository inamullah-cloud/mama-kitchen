import { formatRupees } from "./money.js";
import { element } from "./ui.js";

const area = document.querySelector("#receipt");

/** Fills the print-only receipt and opens the system print window. */
export function printReceipt(receipt) {
  const delivered = new Date(receipt.deliveredAt).toLocaleString("en-PK", {
    dateStyle: "medium",
    timeStyle: "short",
  });
  const customer = [receipt.customerName, receipt.phone, receipt.address].filter(Boolean);
  area.replaceChildren(
    element("h1", "Mama Kitchen"),
    element("p", `Order #${receipt.orderNumber}`),
    element("p", delivered),
    element("hr"),
    element("p", receipt.productName),
    element("p", `${receipt.count} × ${formatRupees(receipt.unitPrice)}`),
    element("h2", `Total: ${formatRupees(receipt.totalSale)}`),
    element("hr"),
    ...customer.map((line) => element("p", line)),
    element("p", "Thank you!"),
  );
  document.body.dataset.print = "receipt";
  window.print();
}

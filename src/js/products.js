import * as api from "./api.js";
import { formatRupees, toPaisa } from "./money.js";
import { openOrder } from "./orders.js";
import { element, onSubmit, showMessage, showView } from "./ui.js";

const cards = document.querySelector("#product-cards");
const productForm = document.querySelector("#product-form");

/** Reads the three product fields shared by the add and edit forms. */
export function readProduct(data) {
  const price = toPaisa(data.get("price"));
  if (price === null) {
    throw new Error("Enter a price such as 250 or 250.50.");
  }
  return { name: data.get("name"), price, ownerName: data.get("ownerName") };
}

function productCard(product) {
  const card = element("article", "", "card");
  card.append(
    element("h3", product.name),
    element("p", `${formatRupees(product.price)} · ${product.ownerName}`),
  );
  const order = element("button", "Order", "primary order");
  order.addEventListener("click", () => openOrder(product));
  card.append(order);
  return card;
}

export async function showDashboard() {
  showView("dashboard");
  try {
    const products = await api.listProducts();
    const empty = element("p", "No products yet. Use Add Product to create one.");
    cards.replaceChildren(...(products.length ? products.map(productCard) : [empty]));
  } catch (problem) {
    showMessage(String(problem), true);
  }
}

export function setUpProducts() {
  onSubmit(productForm, async (data) => {
    await api.createProduct(readProduct(data));
    productForm.reset();
    productForm.elements.name.focus();
    showMessage("Product saved.");
  });
}

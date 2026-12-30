import * as api from "./api.js";
import { formatRupees, toInputValue, toPaisa } from "./money.js";
import { element, onSubmit, showMessage, showView } from "./ui.js";

const cards = document.querySelector("#product-cards");
const dialog = document.querySelector("#price-dialog");
const priceForm = document.querySelector("#price-form");
const productForm = document.querySelector("#product-form");
let editing = null;

function readPrice(data) {
  const price = toPaisa(data.get("price"));
  if (price === null) {
    throw new Error("Enter a price such as 250 or 250.50.");
  }
  return price;
}

function productCard(product) {
  const card = element("article", "", "card");
  const edit = element("button", "Edit Price");
  edit.addEventListener("click", () => openPriceDialog(product));
  card.append(
    element("h3", product.name),
    element("p", formatRupees(product.price), "price"),
    element("p", `Owner: ${product.ownerName}`),
    edit,
  );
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

function openPriceDialog(product) {
  editing = product;
  priceForm.reset();
  priceForm.querySelector(".error").hidden = true;
  priceForm.elements.price.value = toInputValue(product.price);
  document.querySelector("#price-product").textContent = product.name;
  dialog.showModal();
}

export function setUpProducts() {
  onSubmit(productForm, async (data) => {
    await api.createProduct({
      name: data.get("name"),
      price: readPrice(data),
      ownerName: data.get("ownerName"),
    });
    productForm.reset();
    productForm.elements.name.focus();
    showMessage("Product saved.");
  });

  onSubmit(priceForm, async (data) => {
    await api.updateProductPrice(editing.id, readPrice(data));
    dialog.close();
    await showDashboard();
    showMessage("Price updated.");
  });

  dialog.querySelector("[data-close]").addEventListener("click", () => dialog.close());
}

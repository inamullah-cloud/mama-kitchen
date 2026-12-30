import * as api from "./api.js";
import { formatRupees, toInputValue } from "./money.js";
import { readProduct } from "./products.js";
import { element, onSubmit, showMessage, showView } from "./ui.js";

const rows = document.querySelector("#product-rows");
const editDialog = document.querySelector("#edit-dialog");
const editForm = document.querySelector("#edit-form");
const deleteDialog = document.querySelector("#delete-dialog");
const deleteForm = document.querySelector("#delete-form");
let selected = null;

function openDialog(dialog, product) {
  selected = product;
  dialog.querySelector(".error").hidden = true;
  dialog.showModal();
}

function openEdit(product) {
  const { elements } = editForm;
  elements.namedItem("name").value = product.name;
  elements.namedItem("price").value = toInputValue(product.price);
  elements.namedItem("ownerName").value = product.ownerName;
  openDialog(editDialog, product);
}

function openDelete(product) {
  document.querySelector("#delete-product").textContent = product.name;
  openDialog(deleteDialog, product);
}

function productRow(product) {
  const row = element("article", "", "row");
  const details = element("div");
  details.append(
    element("strong", product.name),
    element("p", `${formatRupees(product.price)} · ${product.ownerName}`),
  );
  const edit = element("button", "Edit");
  edit.addEventListener("click", () => openEdit(product));
  const remove = element("button", "Delete");
  remove.addEventListener("click", () => openDelete(product));
  row.append(details, edit, remove);
  return row;
}

export async function showSettings() {
  showView("settings");
  try {
    const products = await api.listProducts();
    const empty = element("p", "No products yet.");
    rows.replaceChildren(...(products.length ? products.map(productRow) : [empty]));
  } catch (problem) {
    showMessage(String(problem), true);
  }
}

async function finish(dialog, message) {
  dialog.close();
  await showSettings();
  showMessage(message);
}

export function setUpSettings() {
  onSubmit(editForm, async (data) => {
    await api.updateProduct({ id: selected.id, ...readProduct(data) });
    await finish(editDialog, "Product updated.");
  });

  onSubmit(deleteForm, async () => {
    await api.deleteProduct(selected.id);
    await finish(deleteDialog, "Product deleted.");
  });

  for (const button of document.querySelectorAll("dialog [data-close]")) {
    button.addEventListener("click", () => button.closest("dialog").close());
  }
}

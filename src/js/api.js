// The only file that talks to the Rust backend.
const { invoke } = window.__TAURI__.core;

export const listProducts = () => invoke("list_products");
export const createProduct = (product) => invoke("create_product", product);
export const updateProductPrice = (id, price) =>
  invoke("update_product_price", { id, price });

// The only file that talks to the Rust backend.
const { invoke } = window.__TAURI__.core;

export const listProducts = () => invoke("list_products");
export const createProduct = (product) => invoke("create_product", product);
export const updateProduct = (product) => invoke("update_product", product);
export const deleteProduct = (id) => invoke("delete_product", { id });

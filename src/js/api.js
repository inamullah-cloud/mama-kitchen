// The only file that talks to the Rust backend.
const { invoke } = window.__TAURI__.core;

export const listProducts = () => invoke("list_products");
export const createProduct = (product) => invoke("create_product", product);
export const updateProduct = (product) => invoke("update_product", product);
export const deleteProduct = (id) => invoke("delete_product", { id });
export const bookOrder = (order) => invoke("book_order", { order });
export const listPendingOrders = (newestFirst) =>
  invoke("list_pending_orders", { newestFirst });
export const deliverOrder = (orderNumber, expense) =>
  invoke("deliver_order", { orderNumber, expense });
export const dailySummary = () => invoke("daily_summary");
export const listRecords = () => invoke("list_records");
export const exportCsv = () => invoke("export_csv");
export const saveBackup = () => invoke("save_backup");
export const chooseBackup = () => invoke("choose_backup");
export const restoreBackup = () => invoke("restore_backup");

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlInputElement, InputEvent, Storage};
use yew::prelude::*;

const STORAGE_KEY: &str = "nota-lokal:draft:v1";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct LineItem {
    description: String,
    quantity: u64,
    unit_price_idr: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct InvoiceDraft {
    business: String,
    customer: String,
    invoice_number: String,
    invoice_date: String,
    payment_note: String,
    tax_percent: String,
    items: Vec<LineItem>,
}

impl Default for InvoiceDraft {
    fn default() -> Self {
        Self {
            business: "Nama usaha Anda".to_string(),
            customer: String::new(),
            invoice_number: "INV-001".to_string(),
            invoice_date: String::new(),
            payment_note: "Pembayaran sesuai kesepakatan.".to_string(),
            tax_percent: "0".to_string(),
            items: vec![LineItem {
                description: "Jasa / produk".to_string(),
                quantity: 1,
                unit_price_idr: 100_000,
            }],
        }
    }
}

#[derive(Debug, PartialEq)]
struct Totals {
    subtotal: u64,
    tax: u64,
    total: u64,
}

fn calculate_totals(items: &[LineItem], tax_percent: u64) -> Totals {
    let subtotal = items.iter().fold(0_u64, |sum, item| {
        sum.saturating_add(item.quantity.saturating_mul(item.unit_price_idr))
    });
    let tax = subtotal.saturating_mul(tax_percent.min(100)) / 100;

    Totals {
        subtotal,
        tax,
        total: subtotal.saturating_add(tax),
    }
}

fn format_idr(amount: u64) -> String {
    let mut digits: Vec<char> = amount.to_string().chars().rev().collect();
    let mut groups = Vec::new();

    while !digits.is_empty() {
        let group: String = digits.drain(..digits.len().min(3)).collect();
        groups.push(group.chars().rev().collect::<String>());
    }
    groups.reverse();

    format!("Rp {}", groups.join("."))
}

fn browser_storage() -> Result<Storage, String> {
    let window = web_sys::window().ok_or_else(|| "Browser window tidak tersedia.".to_string())?;
    window
        .local_storage()
        .map_err(|error| format!("Tidak dapat membuka penyimpanan browser: {error:?}"))?
        .ok_or_else(|| "Penyimpanan lokal browser tidak tersedia.".to_string())
}

fn load_draft() -> Result<Option<InvoiceDraft>, String> {
    let storage = browser_storage()?;
    let Some(value) = storage
        .get_item(STORAGE_KEY)
        .map_err(|error| format!("Tidak dapat membaca draft tersimpan: {error:?}"))?
    else {
        return Ok(None);
    };

    serde_json::from_str(&value)
        .map(Some)
        .map_err(|error| format!("Draft tersimpan tidak dapat dibaca: {error}"))
}

fn save_draft(draft: &InvoiceDraft) -> Result<(), String> {
    let storage = browser_storage()?;
    let value = serde_json::to_string(draft)
        .map_err(|error| format!("Tidak dapat menyiapkan draft untuk disimpan: {error}"))?;

    storage
        .set_item(STORAGE_KEY, &value)
        .map_err(|error| format!("Gagal menyimpan draft di browser: {error:?}"))
}

fn remove_saved_draft() -> Result<(), String> {
    browser_storage()?
        .remove_item(STORAGE_KEY)
        .map_err(|error| format!("Gagal menghapus draft tersimpan: {error:?}"))
}

fn input_field(
    label: &'static str,
    input_type: &'static str,
    value: &str,
    placeholder: &'static str,
    oninput: Callback<InputEvent>,
) -> Html {
    html! {
        <label class="field">
            <span>{ label }</span>
            <input type={input_type} value={value.to_owned()} placeholder={placeholder} {oninput} />
        </label>
    }
}

#[function_component(App)]
fn app() -> Html {
    let stored = use_state(load_draft);
    let initial_draft = match &*stored {
        Ok(Some(draft)) => draft.clone(),
        Ok(None) | Err(_) => InvoiceDraft::default(),
    };
    let initial_status = match &*stored {
        Ok(Some(_)) => "Draft sebelumnya dipulihkan dari browser.".to_string(),
        Ok(None) => "Draft tersimpan otomatis di browser ini.".to_string(),
        Err(error) => error.clone(),
    };
    let business = use_state(|| initial_draft.business.clone());
    let customer = use_state(|| initial_draft.customer.clone());
    let invoice_number = use_state(|| initial_draft.invoice_number.clone());
    let invoice_date = use_state(|| initial_draft.invoice_date.clone());
    let payment_note = use_state(|| initial_draft.payment_note.clone());
    let tax_percent = use_state(|| initial_draft.tax_percent.clone());
    let items = use_state(|| initial_draft.items.clone());
    let dirty = use_state(|| stored.is_ok());
    let storage_status = use_state(|| initial_status.clone());
    let confirm_clear = use_state(|| false);

    let on_business = {
        let business = business.clone();
        let dirty = dirty.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            business.set(input.value());
            dirty.set(true);
        })
    };
    let on_customer = {
        let customer = customer.clone();
        let dirty = dirty.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            customer.set(input.value());
            dirty.set(true);
        })
    };
    let on_invoice_number = {
        let invoice_number = invoice_number.clone();
        let dirty = dirty.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            invoice_number.set(input.value());
            dirty.set(true);
        })
    };
    let on_invoice_date = {
        let invoice_date = invoice_date.clone();
        let dirty = dirty.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            invoice_date.set(input.value());
            dirty.set(true);
        })
    };
    let on_payment_note = {
        let payment_note = payment_note.clone();
        let dirty = dirty.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            payment_note.set(input.value());
            dirty.set(true);
        })
    };
    let on_tax_percent = {
        let tax_percent = tax_percent.clone();
        let dirty = dirty.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            let value = input.value().parse::<u64>().unwrap_or(0).min(100);
            tax_percent.set(value.to_string());
            dirty.set(true);
        })
    };
    let on_add_item = {
        let items = items.clone();
        let dirty = dirty.clone();
        Callback::from(move |_| {
            let mut next = (*items).clone();
            next.push(LineItem {
                description: String::new(),
                quantity: 1,
                unit_price_idr: 0,
            });
            items.set(next);
            dirty.set(true);
        })
    };
    let on_clear_draft = {
        let confirm_clear = confirm_clear.clone();
        let storage_status = storage_status.clone();
        Callback::from(move |_| {
            confirm_clear.set(true);
            storage_status.set("Konfirmasi sebelum menghapus draft lokal.".to_string());
        })
    };
    let on_cancel_clear = {
        let confirm_clear = confirm_clear.clone();
        let storage_status = storage_status.clone();
        Callback::from(move |_| {
            confirm_clear.set(false);
            storage_status.set("Draft lokal tetap tersimpan.".to_string());
        })
    };
    let on_confirm_clear = {
        let business = business.clone();
        let customer = customer.clone();
        let invoice_number = invoice_number.clone();
        let invoice_date = invoice_date.clone();
        let payment_note = payment_note.clone();
        let tax_percent = tax_percent.clone();
        let items = items.clone();
        let dirty = dirty.clone();
        let storage_status = storage_status.clone();
        let confirm_clear = confirm_clear.clone();
        Callback::from(move |_| match remove_saved_draft() {
            Ok(()) => {
                let defaults = InvoiceDraft::default();
                business.set(defaults.business);
                customer.set(defaults.customer);
                invoice_number.set(defaults.invoice_number);
                invoice_date.set(defaults.invoice_date);
                payment_note.set(defaults.payment_note);
                tax_percent.set(defaults.tax_percent);
                items.set(defaults.items);
                dirty.set(false);
                confirm_clear.set(false);
                storage_status.set("Draft tersimpan di browser telah dihapus.".to_string());
            }
            Err(error) => storage_status.set(error),
        })
    };
    let on_print = Callback::from(|_| {
        if let Some(window) = web_sys::window() {
            let _ = window.print();
        }
    });

    let draft_to_save = InvoiceDraft {
        business: (*business).clone(),
        customer: (*customer).clone(),
        invoice_number: (*invoice_number).clone(),
        invoice_date: (*invoice_date).clone(),
        payment_note: (*payment_note).clone(),
        tax_percent: (*tax_percent).clone(),
        items: (*items).clone(),
    };
    {
        let dirty = dirty.clone();
        let storage_status = storage_status.clone();
        use_effect_with(draft_to_save, move |draft| {
            if *dirty {
                storage_status.set(match save_draft(draft) {
                    Ok(()) => "Draft tersimpan otomatis di browser ini.".to_string(),
                    Err(error) => error,
                });
            }
            || ()
        });
    }

    let parsed_tax = tax_percent.parse::<u64>().unwrap_or(0).min(100);
    let totals = calculate_totals(&items, parsed_tax);

    html! {
        <div class="app-shell">
            <header class="topbar screen-only">
                <a class="brand" href="#top">{ "nota lokal" }</a>
                <span>{ "Invoice sederhana, data tetap di perangkat Anda" }</span>
            </header>

            <main id="top">
                <section class="intro screen-only">
                    <p class="eyebrow">{ "GRATIS - TANPA LOGIN" }</p>
                    <h1>{ "Buat invoice yang siap dikirim." }</h1>
                    <p>{ "Isi detail transaksi, periksa preview, lalu cetak atau simpan sebagai PDF." }</p>
                </section>

                <div class="workspace">
                    <aside class="editor screen-only">
                        <h2>{ "Detail invoice" }</h2>
                        { input_field("Nama usaha", "text", &business, "Contoh: Studio Anda", on_business) }
                        { input_field("Nama pelanggan", "text", &customer, "Nama penerima invoice", on_customer) }

                        <div class="two-fields">
                            { input_field("Nomor invoice", "text", &invoice_number, "INV-001", on_invoice_number) }
                            { input_field("Tanggal", "date", &invoice_date, "", on_invoice_date) }
                        </div>

                        <div class="section-heading">
                            <h3>{ "Item" }</h3>
                            <button class="secondary-button" type="button" onclick={on_add_item}>{ "+ Tambah item" }</button>
                        </div>

                        <div class="items-editor">
                            { for items.iter().enumerate().map(|(index, item)| {
                                let on_description = {
                                    let items = items.clone();
                                    let dirty = dirty.clone();
                                    Callback::from(move |event: InputEvent| {
                                        let input: HtmlInputElement = event.target_unchecked_into();
                                        let mut next = (*items).clone();
                                        if let Some(item) = next.get_mut(index) {
                                            item.description = input.value();
                                        }
                                        items.set(next);
                                        dirty.set(true);
                                    })
                                };
                                let on_quantity = {
                                    let items = items.clone();
                                    let dirty = dirty.clone();
                                    Callback::from(move |event: InputEvent| {
                                        let input: HtmlInputElement = event.target_unchecked_into();
                                        let value = input.value().parse::<u64>().unwrap_or(1).max(1);
                                        let mut next = (*items).clone();
                                        if let Some(item) = next.get_mut(index) {
                                            item.quantity = value;
                                        }
                                        items.set(next);
                                        dirty.set(true);
                                    })
                                };
                                let on_unit_price = {
                                    let items = items.clone();
                                    let dirty = dirty.clone();
                                    Callback::from(move |event: InputEvent| {
                                        let input: HtmlInputElement = event.target_unchecked_into();
                                        let value = input.value().parse::<u64>().unwrap_or(0);
                                        let mut next = (*items).clone();
                                        if let Some(item) = next.get_mut(index) {
                                            item.unit_price_idr = value;
                                        }
                                        items.set(next);
                                        dirty.set(true);
                                    })
                                };
                                let on_remove = {
                                    let items = items.clone();
                                    let dirty = dirty.clone();
                                    Callback::from(move |_| {
                                        let mut next = (*items).clone();
                                        if index < next.len() {
                                            next.remove(index);
                                        }
                                        items.set(next);
                                        dirty.set(true);
                                    })
                                };
                                html! {
                                    <div class="item-editor" key={index.to_string()}>
                                        <label class="field">
                                            <span>{ "Deskripsi" }</span>
                                            <input type="text" value={item.description.clone()} placeholder="Nama jasa atau produk" oninput={on_description} />
                                        </label>
                                        <div class="item-numbers">
                                            <label class="field">
                                                <span>{ "Jumlah" }</span>
                                                <input type="number" min="1" value={item.quantity.to_string()} oninput={on_quantity} />
                                            </label>
                                            <label class="field">
                                                <span>{ "Harga satuan (IDR)" }</span>
                                                <input type="number" min="0" value={item.unit_price_idr.to_string()} oninput={on_unit_price} />
                                            </label>
                                            <button class="remove-button" type="button" aria-label="Hapus item" onclick={on_remove}>{ "Hapus" }</button>
                                        </div>
                                    </div>
                                }
                            }) }
                        </div>

                        { input_field("Pajak (%) - opsional", "number", &tax_percent, "0", on_tax_percent) }
                        <p class="field-hint">{ "Masukkan tarif sesuai kesepakatan/kebutuhan Anda. Aplikasi ini tidak menentukan kewajiban pajak." }</p>
                        { input_field("Catatan pembayaran", "text", &payment_note, "Instruksi pembayaran", on_payment_note) }

                        <button class="primary-button" type="button" onclick={on_print}>{ "Cetak / Simpan PDF" }</button>
                        <p class="privacy-note" role="status" aria-live="polite">{ (*storage_status).clone() }</p>
                        <p class="privacy-note">{ "Draft disimpan di browser ini, tidak dikirim ke server. Hapus data tersimpan jika memakai perangkat bersama." }</p>
                        if *confirm_clear {
                            <div class="clear-confirm" role="group" aria-label="Konfirmasi hapus draft">
                                <span>{ "Hapus draft lokal dan kembalikan form ke nilai awal?" }</span>
                                <div class="clear-actions">
                                    <button class="clear-cancel" type="button" onclick={on_cancel_clear}>{ "Batal" }</button>
                                    <button class="clear-button" type="button" onclick={on_confirm_clear}>{ "Ya, hapus draft" }</button>
                                </div>
                            </div>
                        } else {
                            <button class="clear-button" type="button" onclick={on_clear_draft}>{ "Hapus draft tersimpan" }</button>
                        }
                    </aside>

                    <section class="preview-wrap" aria-label="Preview invoice">
                        <article class="paper">
                            <div class="invoice-heading">
                                <div>
                                    <p class="eyebrow">{ "DARI" }</p>
                                    <h2>{ (*business).clone() }</h2>
                                </div>
                                <div class="invoice-label">
                                    <p>{ "INVOICE" }</p>
                                    <strong>{ (*invoice_number).clone() }</strong>
                                </div>
                            </div>

                            <div class="recipient-grid">
                                <div>
                                    <p class="eyebrow">{ "TAGIHAN KEPADA" }</p>
                                    <strong>{ if customer.is_empty() { "Nama pelanggan" } else { &customer } }</strong>
                                </div>
                                <div>
                                    <p class="eyebrow">{ "TANGGAL" }</p>
                                    <strong>{ if invoice_date.is_empty() { "Belum diisi" } else { &invoice_date } }</strong>
                                </div>
                            </div>

                            <table class="invoice-table">
                                <thead>
                                    <tr>
                                        <th>{ "Deskripsi" }</th>
                                        <th>{ "Jumlah" }</th>
                                        <th>{ "Harga satuan" }</th>
                                        <th>{ "Total" }</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    { for items.iter().map(|item| html! {
                                        <tr>
                                            <td>{ if item.description.is_empty() { "Item" } else { &item.description } }</td>
                                            <td>{ item.quantity }</td>
                                            <td>{ format_idr(item.unit_price_idr) }</td>
                                            <td>{ format_idr(item.quantity.saturating_mul(item.unit_price_idr)) }</td>
                                        </tr>
                                    }) }
                                </tbody>
                            </table>

                            <div class="totals">
                                <div><span>{ "Subtotal" }</span><strong>{ format_idr(totals.subtotal) }</strong></div>
                                <div><span>{ format!("Pajak ({}%)", parsed_tax) }</span><strong>{ format_idr(totals.tax) }</strong></div>
                                <div class="grand-total"><span>{ "Total" }</span><strong>{ format_idr(totals.total) }</strong></div>
                            </div>

                            <footer class="invoice-footer">
                                <p class="eyebrow">{ "CATATAN" }</p>
                                <p>{ if payment_note.is_empty() { "Terima kasih atas kepercayaan Anda." } else { &payment_note } }</p>
                            </footer>
                        </article>
                    </section>
                </div>
            </main>
        </div>
    }
}

#[wasm_bindgen]
pub fn run_app() {
    let document = web_sys::window()
        .expect("no global window found")
        .document()
        .expect("no document found");

    let root: Element = document
        .get_element_by_id("app")
        .expect("element with id 'app' not found");

    yew::Renderer::<App>::with_root(root).render();
}

#[cfg(test)]
mod tests {
    use super::{calculate_totals, format_idr, InvoiceDraft, LineItem};

    #[test]
    fn formats_indonesian_rupiah_with_group_separators() {
        assert_eq!(format_idr(0), "Rp 0");
        assert_eq!(format_idr(1_234_567), "Rp 1.234.567");
    }

    #[test]
    fn calculates_integer_subtotal_tax_and_total() {
        let items = [
            LineItem {
                description: "A".to_string(),
                quantity: 2,
                unit_price_idr: 125_000,
            },
            LineItem {
                description: "B".to_string(),
                quantity: 1,
                unit_price_idr: 50_000,
            },
        ];

        assert_eq!(
            calculate_totals(&items, 11),
            super::Totals {
                subtotal: 300_000,
                tax: 33_000,
                total: 333_000,
            }
        );
    }

    #[test]
    fn clamps_tax_and_saturates_large_amounts() {
        let items = [LineItem {
            description: "Large".to_string(),
            quantity: u64::MAX,
            unit_price_idr: 2,
        }];

        assert_eq!(
            calculate_totals(&items, 150),
            super::Totals {
                subtotal: u64::MAX,
                tax: u64::MAX / 100,
                total: u64::MAX,
            }
        );
    }

    #[test]
    fn invoice_draft_round_trips_as_json() {
        let draft = InvoiceDraft::default();
        let encoded = serde_json::to_string(&draft).unwrap();
        let decoded: InvoiceDraft = serde_json::from_str(&encoded).unwrap();

        assert_eq!(decoded, draft);
    }
}

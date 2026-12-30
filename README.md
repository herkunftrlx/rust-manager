<img width="1919" height="1079" alt="Ekran görüntüsü 2026-12-04 011753" src="https://github.com/user-attachments/assets/59a9010b-38d8-43be-a64c-03c1031f590d" />
<img width="1107" height="618" alt="Ekran görüntüsü 2026-12-04 011805" src="https://github.com/user-attachments/assets/dce5a84e-dc8e-4f15-ab6e-fd554fe1690a" />
<img width="1917" height="1039" alt="Ekran görüntüsü 2026-12-04 012159" src="https://github.com/user-attachments/assets/7068c2e8-e537-462c-b6cf-4550d67e0165" />

# rust-manager (crab-top)

> **English overview:** Ultra-fast, interactive Windows 11 terminal Task Manager and live process monitor written in 100% safe pure Rust (`ratatui`, `crossterm`, `sysinfo`) — real-time CPU sparkline, memory/CPU/PID/name sorting, live `/` search filter, and process kill (`Shift+K`/`Del`).

> Windows 11 için saf Rust ile yazılmış; ışık hızında, etkileşimli terminal Görev Yöneticisi ve Süreç İzleyici.  
> C++ tuzakları yok. Bellek sızıntısı yok. Çalışma zamanı takılması yok.

## Hızlı Kurulum

- **Taşınabilir İkili (Portable):** [**Releases**](https://github.com/herkunftrlx/rust-manager/releases/latest) sayfasından `rust-manager-windows-x64.zip` dosyasını indirip doğrudan çalıştırabilirsin.
- **Cargo ile Tek Komutla:**

```powershell
cargo install --git https://github.com/herkunftrlx/rust-manager
```

---

## Özellikler

- **Gerçek Zamanlı Göstergeler:** Dinamik renk eşiklerine sahip görsel CPU ve RAM kullanım göstergeleri.
- **CPU Geçmiş Grafiği (*Sparkline*):** Küresel işlemci yükünün canlı kayan grafiği.
- **Etkileşimli Süreç Tablosu:**
- `↑` / `↓` veya Vim tuşlarıyla (`j` / `k`) akıcı gezinin.
- **Bellek (`m`)**, **CPU (`c`)**, **PID (`p`)** veya **Ad (`n`)** ölçütüne göre anında sıralayın.
- `/` tuşuyla süreçleri anlık arayın ve filtreleyin.
- Kontrolden çıkan veya donmuş süreçleri `Shift + K` ya da `Del` ile sonlandırın.
- **Bellek Güvenli:** %100 güvenli Rust, sıfır `unsafe` bloğu, sınır kontrollü sistem telemetrisi.
- **Ultra Hafif:** Yaklaşık ~2 MB RAM kullanır ve boştayken ~%0 CPU tüketir.

---

## Kısayollar

| Tuş | İşlem |
| :--- | :--- |
| `↑` / `k` | Seçimi yukarı taşı |
| `↓` / `j` | Seçimi aşağı taşı |
| `m` | **Belleğe** göre sırala (azalan) |
| `c` | **CPU Kullanımına** göre sırala (azalan) |
| `p` | **PID** numarasına göre sırala |
| `n` | **Ada** göre alfabetik sırala |
| `/` | Süreçleri filtrele (yazın, onay için `Enter`, iptal için `Esc`) |
| `Shift + K` / `Del` | Seçili süreci sonlandır |
| `q` / `Esc` | Uygulamadan çık |

---

## Kurulum ve Çalıştırma

### Seçenek 1: Taşınabilir İkili (Portable)
[**Releases**](https://github.com/herkunftrlx/rust-manager/releases) sayfasından güncel `rust-manager.exe` (veya `rust-manager-windows-x64.zip`) dosyasını indirip doğrudan terminalden çalıştırabilirsiniz.

### Seçenek 2: Kaynak Koddan Derleme ve Kurulum

Sisteminizde [Rust & Cargo](https://rustup.rs/) kurulu olmalıdır.

```powershell
git clone https://github.com/herkunftrlx/rust-manager.git
cd rust-manager
cargo run --release
```

Windows üzerinde her yerden çalıştırmak için genel kurulum yapabilirsiniz:

```powershell
cargo install --path .
```

Artık herhangi bir terminalden şu komutu yazarak başlatabilirsiniz:

```powershell
rust-manager
```

---

## Mimari ve Teknoloji Yığını

- **[ratatui](https://github.com/ratatui/ratatui)** — Çift tamponlu kare farkı (frame diffing) ile modern terminal arayüzü çizimi.
- **[crossterm](https://github.com/crossterm-rs/crossterm)** — Doğrudan Windows konsol girişi ve ham mod yönetimi.
- **[sysinfo](https://github.com/GuillaumeGomez/sysinfo)** — Yerel Windows NT / Win32 süreç ve donanım telemetrisi.

---

## Doğrulama (SHA-256 ve Derleme Kanıtı)

Her resmi Windows sürüm ikilisi, doğrudan bu deponun kaynak kodundan GitHub Actions (`windows-latest`) üzerinde derlenir; `SHA256SUMS.txt` dosyası ve kriptografik **GitHub Build Provenance Attestation** ile yayımlanır:

```powershell
# SHA256SUMS.txt veya GitHub Release tablosundaki değerle karşılaştırın
Get-FileHash .\rust-manager.exe -Algorithm SHA256

# İsteğe bağlı: İkili dosyanın bu GitHub deposundan derlendiğini kriptografik olarak doğrulayın
gh attestation verify .\rust-manager.exe --repo herkunftrlx/rust-manager
```

---

## Lisans

[MIT Lisansı](LICENSE) altında lisanslanmıştır. Deniz (**`@herkunftrlx`**) tarafından 🦀 ile tasarlandı.

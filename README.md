# fiber_tray
"Un lanciatore di sistema (System Tray) ultra-leggero scritto in Rust per Fiber Guard IA. Agisce da 'telecomando' per avviare in sicurezza l'antivirus principale con privilegi di root su Linux."
# 🔘 Fiber Guard - Tray Icon Launcher

Questo è il modulo "telecomando" (System Tray) per l'ecosistema **Fiber Guard IA**. È un'applicazione ultra-leggera scritta in Rust che risiede silenziosamente nella barra delle applicazioni (vicino all'orologio) e funge da lanciatore per il motore antivirus principale.



## 🎯 Perché questo modulo separato?
Su Linux, l'esecuzione di interfacce grafiche complesse (GUI) direttamente con privilegi di `root` (necessari per analizzare il traffico di rete) è sconsigliata e spesso bloccata dai server grafici moderni come Wayland. 

Questo modulo risolve il problema con un'**architettura disaccoppiata**:
1. Il `fiber_tray` viene avviato all'accensione del PC con i normali privilegi utente.
2. Consuma zero risorse rimanendo in attesa (`tao` event loop).
3. Quando l'utente clicca su "Apri Fiber Guard", il tray genera una chiamata di sistema (`x-terminal-emulator -e sudo ...`) che lancia in sicurezza il core dell'antivirus chiedendo la password all'istante, bypassando i conflitti grafici.

## 🛠️ Tecnologie Utilizzate
* **Rust** (Edizione 2021)
* `tray-icon` per la renderizzazione multipiattaforma del menu a tendina.
* `tao` per la gestione del loop degli eventi in background.

## 🚀 Come Compilare
Assicurati di aver inserito un'immagine `icon.png` valida nella root del progetto.
```bash
cargo build --release

# Wheel App

[Português (Brasil)](README.pt-BR.md)

Configure a **Logitech G920 Driving Force on Windows** and switch settings automatically when a game takes focus. Each profile stores steering rotation, wheel strength, keyboard shortcuts, and button combinations.

![Wheel App showing the G920, steering angle, rotation and strength settings, and live pedal meters with simulated input](docs/images/wheel-app.png)

## First drive

1. **Keep Logitech G HUB installed, but exit it from the Windows system tray.** Wheel App uses a Logitech driver to switch the G920 into PC mode. Games also rely on Logitech’s drivers and DLL for force feedback.
2. Connect the wheel to power and USB. Run the Wheel App installer or [build from source](#build-from-source), then open the app.
3. On **Volante**, look for **Conectado**. Turn the wheel and press each pedal to check the live readings. Wheel App also switches the wheel back into PC mode after a USB reconnect.
4. Set **Rotação** (40°–900°) and **Força do volante** (0–100%) for the active profile.

The interface is in Brazilian Portuguese. Closing the window keeps your mappings active in the background. To quit, right-click the tray icon and select **Sair**.

## Set up a game profile

1. Open **Perfis → Novo perfil → Escolher jogo instalado**.
2. Select a game and check the executable names. Choose the process that runs while you drive, which can differ from the launcher.
3. Select **Criar perfil para este jogo**, then **Criar perfil**. To reuse your settings, choose an existing profile and click **Vincular jogo**.
4. Configure the wheel and buttons for that profile. When a linked executable takes focus, Wheel App activates the profile. Unlinked windows leave the current profile active. You can also switch profiles from the top-right menu.

**Missing a game?** Use **Buscar novamente** to refresh the list. Wheel App reads local Steam and Epic Games manifests and checks common game folders on fixed drives. It can use cached Steam artwork. The scan never launches games and may miss custom installation folders.

For a manual setup, open **Perfis → Novo perfil**, enter a name, and choose **Criar perfil manual**. Under **Editar executáveis**, enter filenames such as `race.exe, race64.exe`. Find the names in Windows Task Manager under **Details**. Matching uses the filename, including `.exe`, without the folder path.

## Map wheel buttons

For a single button, click it on the wheel illustration in **Volante**. Choose **Clique para gravar**, press and release a key or shortcut such as **Ctrl + K**, then select **Concluir**. You can also pick a key from the list in **Botões → Individuais**.

### Example — use A + B for the pit limiter

1. In the game, assign **P** to the pit limiter. Clear any game actions assigned directly to **A** and **B** if you want them to trigger only your Wheel App mappings.
2. Open **Botões → Combinações → Nova combinação**. Select **A** and **B** on the illustration or press them together on the wheel.
3. Record **P** and choose **Salvar combinação**. Wheel App holds **P** while both buttons are down and releases it when you release either one.

**Bloquear as funções individuais** suppresses the individual mappings inside Wheel App during the combination. The game still receives the original wheel inputs. Enable **Exigir toque simultâneo** to require the buttons to be pressed within a short time window. Leave it off to hold one button and tap another.

## Check the pedals

Open **Pedais** and press each pedal through its full travel. Compare the current reading with the highest value since you opened the screen. Release all pedals and choose **Zerar máximos** to repeat the test. This resets the recorded peaks and leaves calibration unchanged.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Rotation or strength changes unexpectedly | Exit G HUB from the tray and check which profile is active. |
| One press triggers two actions | Remove the original wheel binding in the game and bind the keyboard shortcut instead. |
| Shortcuts do nothing | Finish editing and focus the game. Wheel App pauses keyboard output while its mapping editor has focus. If the game runs as administrator, Wheel App also needs administrator privileges. |
| The wrong profile stays active | Check the running game's filename in Task Manager and update **Editar executáveis**. |

## Hardware support

Verified on a physical G920 (rev. 96.04) with G HUB closed — steering, pedals, wheel buttons, combinations, rotation, strength, and USB reconnection. The H-pattern shifter and in-game force feedback still need verification. Wheel App does not provide a virtual wheel, custom sensitivity curves, or combined pedals.

## Build from source

Use Windows with Node.js and npm, Rust with the MSVC toolchain, Visual Studio Build Tools with **Desktop development with C++**, and the WebView2 Runtime. From the repository root, run

```powershell
npm ci
npm run tauri dev
```

To create the Windows executable and installer, run `npm run tauri build`. Find the executable at `target/release/wheel-app.exe` and the NSIS installer under `target/release/bundle/nsis/`.

| Command | Purpose |
| --- | --- |
| `npm run dev` | Preview the UI in a browser with simulated input. Try `mockInput(['a', 'b'], ['1'])` in the browser console. |
| `npm run build` | Check Svelte and TypeScript and build the frontend. |
| `cargo test --workspace -- --skip windows_receives_the_key` | Run Rust tests without sending a real keystroke to Windows. |
| `npm test` | Run the Rust workspace tests, including one that sends **F24** to Windows. |
| `cargo run -p wheel-device --example probe` | Read rotation and strength from a connected wheel. |

## Code layout

- [crates/core](crates/core) handles profiles and button combinations independently of Windows and the hardware.
- [crates/device](crates/device) decodes G920 reports, applies wheel settings, and switches device modes.
- [src-tauri](src-tauri) handles Windows input, game discovery, profile storage, and the system tray.
- [src](src) contains the Svelte interface, shared state, and interactive wheel diagram.

To add a device, start with a control list and report decoder in `crates/device`. Control IDs include a device prefix such as `g920/a`. Supporting multiple devices also requires updating the runtime to open them and adapting the wheel illustration and control labels.

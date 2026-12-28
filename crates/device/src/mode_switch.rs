//! Coloca o G920 em modo PC.
//!
//! O volante liga em modo Xbox. O pacote de drivers da Logitech associa esse modo ao WinUSB,
//! o que permite enviar o comando sem o G HUB aberto. O volante então se reconecta como HID.

use std::ptr::{null, null_mut};
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::Usb::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;

/// `DeviceInterfaceGUIDs` de `logi_win_usb.inf`: {2A39A05F-823B-4C2E-BCD6-E80CD927B6EF}
const INTERFACE: GUID = GUID::from_u128(0x2A39A05F_823B_4C2E_BCD6_E80CD927B6EF);
/// Mesma mensagem e endpoint do usb_modeswitch (`046d:c261`).
const SWITCH_TO_HID: [u8; 5] = [0x0F, 0x00, 0x01, 0x01, 0x42];
const ENDPOINT_OUT: u8 = 0x01;
const WRITE_TIMEOUT_MS: u32 = 1000;

/// Envia o comando se houver um G920 em modo Xbox. `Ok(false)` = nenhum encontrado.
pub fn switch_g920_to_hid() -> Result<bool, String> {
    let Some(path) = find_path("vid_046d&pid_c261")? else { return Ok(false) };
    // SAFETY: `path` termina em zero; os identificadores abertos são fechados abaixo.
    unsafe {
        let file = CreateFileW(
            path.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
            null_mut(),
        );
        if file == INVALID_HANDLE_VALUE {
            return Err(last_error("abrir o volante em modo Xbox"));
        }
        let mut usb = null_mut();
        let result = if WinUsb_Initialize(file, &mut usb) == 0 {
            Err(last_error("iniciar o WinUSB"))
        } else {
            let timeout = WRITE_TIMEOUT_MS;
            WinUsb_SetPipePolicy(usb, ENDPOINT_OUT, PIPE_TRANSFER_TIMEOUT, 4, (&raw const timeout).cast());
            let mut sent = 0;
            let ok = WinUsb_WritePipe(
                usb,
                ENDPOINT_OUT,
                SWITCH_TO_HID.as_ptr(),
                SWITCH_TO_HID.len() as u32,
                &mut sent,
                null_mut(),
            );
            let result = if ok == 0 { Err(last_error("trocar o modo do volante")) } else { Ok(true) };
            WinUsb_Free(usb);
            result
        };
        CloseHandle(file);
        result
    }
}

fn find_path(hardware_id: &str) -> Result<Option<Vec<u16>>, String> {
    // SAFETY: segue o protocolo de SetupDi*; a lista é destruída antes de retornar.
    unsafe {
        let list = SetupDiGetClassDevsW(&INTERFACE, null(), null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        if list == INVALID_HANDLE_VALUE as HDEVINFO {
            return Err(last_error("listar dispositivos USB"));
        }
        let mut found = None;
        let mut index = 0;
        loop {
            let mut data: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            data.cbSize = size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(list, null(), &INTERFACE, index, &mut data) == 0 {
                break;
            }
            index += 1;
            // u32 garante o alinhamento exigido pela estrutura de tamanho variável.
            let mut buffer = [0u32; 512];
            let detail = buffer.as_mut_ptr().cast::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
            (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            let size = size_of_val(&buffer) as u32;
            if SetupDiGetDeviceInterfaceDetailW(list, &data, detail, size, null_mut(), null_mut()) == 0 {
                continue;
            }
            let start = (&raw const (*detail).DevicePath).cast::<u16>();
            let len = (0..).take_while(|&i| *start.add(i) != 0).count();
            let path = std::slice::from_raw_parts(start, len + 1).to_vec();
            if String::from_utf16_lossy(&path).to_lowercase().contains(hardware_id) {
                found = Some(path);
                break;
            }
        }
        SetupDiDestroyDeviceInfoList(list);
        Ok(found)
    }
}

fn last_error(what: &str) -> String {
    format!("falha ao {what}: {}", std::io::Error::last_os_error())
}

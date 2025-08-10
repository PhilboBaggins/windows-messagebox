use windows::{
    Win32::Foundation::*, Win32::System::Threading::*, Win32::UI::WindowsAndMessaging::*, core::*,
};

fn main() -> Result<()> {
    unsafe {
        loop {
            let result = MessageBoxW(
                None,
                w!("The world is ending"),
                w!("Information"),
                MB_ICONINFORMATION | MB_RETRYCANCEL,
            );

            match result {
                IDRETRY => {
                    //println!("User clicked Retry");

                    let event = CreateEventW(None, true, false, None)?;
                    //SetEvent(event)?;
                    WaitForSingleObject(event, 1000);
                    CloseHandle(event)?;
                }
                _ => {
                    break; // Exit the loop
                }
            }
        }
    }

    Ok(())
}

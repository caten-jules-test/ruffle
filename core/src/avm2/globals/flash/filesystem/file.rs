use crate::avm2::activation::Activation;
use crate::avm2::array::ArrayStorage;
use crate::avm2::error::Error;
use crate::avm2::object::ArrayObject;
use crate::avm2::value::Value;
use crate::avm2::parameters::ParametersExt;
use crate::string::AvmString;
use std::path::PathBuf;

pub use crate::avm2::object::file_reference_allocator as file_allocator;

pub fn file_constructor<'gc>(
    _activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        if let Some(path) = args.try_get_string(0) {
            this.set_path(Some(PathBuf::from(path.to_string())));
        }
    }
    Ok(Value::Undefined)
}

pub fn get_application_directory<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let path = activation.context.filesystem.get_application_directory();
    let file_class = activation.avm2().classes().file;
    let this = file_class.construct(activation, &[])?.as_object().unwrap().as_file_reference().unwrap();
    this.set_path(Some(path));
    Ok(this.into())
}

pub fn get_application_storage_directory<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let path = activation.context.filesystem.get_application_storage_directory();
    let file_class = activation.avm2().classes().file;
    let this = file_class.construct(activation, &[])?.as_object().unwrap().as_file_reference().unwrap();
    this.set_path(Some(path));
    Ok(this.into())
}

pub fn get_documents_directory<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let path = activation.context.filesystem.get_documents_directory();
    let file_class = activation.avm2().classes().file;
    let this = file_class.construct(activation, &[])?.as_object().unwrap().as_file_reference().unwrap();
    this.set_path(Some(path));
    Ok(this.into())
}

pub fn get_user_directory<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let path = activation.context.filesystem.get_user_directory();
    let file_class = activation.avm2().classes().file;
    let this = file_class.construct(activation, &[])?.as_object().unwrap().as_file_reference().unwrap();
    this.set_path(Some(path));
    Ok(this.into())
}

pub fn get_desktop_directory<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let path = activation.context.filesystem.get_desktop_directory();
    let file_class = activation.avm2().classes().file;
    let this = file_class.construct(activation, &[])?.as_object().unwrap().as_file_reference().unwrap();
    this.set_path(Some(path));
    Ok(this.into())
}

pub fn get_separator<'gc>(
    activation: &mut Activation<'_, 'gc>,
    _this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    Ok(AvmString::new_utf8(activation.gc(), std::path::MAIN_SEPARATOR.to_string()).into())
}

pub fn resolve_path<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_to_resolve = args.get_string(activation, 0);
        let file_class = activation.avm2().classes().file;
        let new_file = file_class.construct(activation, &[])?.as_object().unwrap().as_file_reference().unwrap();

        let path_borrow = this.path();
        if let Some(base_path) = path_borrow.as_ref() {
            let mut new_path = base_path.clone();
            new_path.push(path_to_resolve.to_string());
            new_file.set_path(Some(new_path));
        } else {
            new_file.set_path(Some(PathBuf::from(path_to_resolve.to_string())));
        }
        return Ok(new_file.into());
    }
    Ok(Value::Null)
}

pub fn get_exists<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_borrow = this.path();
        if let Some(path) = path_borrow.as_ref() {
            return Ok(activation.context.filesystem.exists(path).into());
        }
    }
    Ok(false.into())
}

pub fn get_is_directory<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_borrow = this.path();
        if let Some(path) = path_borrow.as_ref() {
            return Ok(activation.context.filesystem.is_directory(path).into());
        }
    }
    Ok(false.into())
}

pub fn get_native_path<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_borrow = this.path();
        if let Some(path) = path_borrow.as_ref() {
            return Ok(AvmString::new_utf8(activation.gc(), path.to_string_lossy().to_string()).into());
        }
    }
    Ok(AvmString::new_utf8(activation.gc(), "").into())
}

pub fn get_url<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_borrow = this.path();
        if let Some(path) = path_borrow.as_ref() {
            let url = format!("file://{}", path.to_string_lossy());
            return Ok(AvmString::new_utf8(activation.gc(), url).into());
        }
    }
    Ok(AvmString::new_utf8(activation.gc(), "").into())
}

pub fn canonicalize<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_to_set = {
            let path_borrow = this.path();
            if let Some(path) = path_borrow.as_ref() {
                activation.context.filesystem.canonicalize(path).ok()
            } else {
                None
            }
        };
        if let Some(path) = path_to_set {
            this.set_path(Some(path));
        }
    }
    Ok(Value::Undefined)
}

pub fn delete_file<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_borrow = this.path();
        if let Some(path) = path_borrow.as_ref() {
            let _ = activation.context.filesystem.remove_file(path);
        }
    }
    Ok(Value::Undefined)
}

pub fn create_directory<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_borrow = this.path();
        if let Some(path) = path_borrow.as_ref() {
            let _ = activation.context.filesystem.create_directory(path);
        }
    }
    Ok(Value::Undefined)
}

pub fn delete_directory<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let recursive = args.get_bool(0);
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_borrow = this.path();
        if let Some(path) = path_borrow.as_ref() {
            let _ = activation.context.filesystem.remove_directory(path, recursive);
        }
    }
    Ok(Value::Undefined)
}

pub fn get_directory_listing<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    _args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    if let Some(this) = this.as_object().and_then(|o| o.as_file_reference()) {
        let path_borrow = this.path();
        if let Some(path) = path_borrow.as_ref() {
            let mut entries = Vec::new();
            if let Ok(read_dir) = activation.context.filesystem.read_directory(path) {
                let file_class = activation.avm2().classes().file;
                for entry_path in read_dir {
                    let new_file = file_class.construct(activation, &[])?.as_object().unwrap().as_file_reference().unwrap();
                    new_file.set_path(Some(entry_path));
                    entries.push(Some(Value::Object(new_file.into())));
                }
            }
            let storage = ArrayStorage::from_storage(entries);
            return Ok(ArrayObject::from_storage(activation.context, storage).into());
        }
    }
    Ok(Value::Null)
}

pub fn move_to<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let new_location = args.get_object(activation, 0, "newLocation")?;
    let overwrite = args.get_bool(1);

    if let Some(this_obj) = this.as_object() {
        if let Some(this_file) = this_obj.as_file_reference() {
            if let Some(new_path_obj) = new_location.as_file_reference() {
                let path = this_file.path().as_ref().cloned();
                let new_path = new_path_obj.path().as_ref().cloned();
                if let (Some(path), Some(new_path)) = (path, new_path) {
                    let _ = activation.context.filesystem.rename(&path, &new_path, overwrite);
                }
            }
        }
    }
    Ok(Value::Undefined)
}

pub fn copy_to<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    args: &[Value<'gc>],
) -> Result<Value<'gc>, Error<'gc>> {
    let new_location = args.get_object(activation, 0, "newLocation")?;
    let overwrite = args.get_bool(1);

    if let Some(this_obj) = this.as_object() {
        if let Some(this_file) = this_obj.as_file_reference() {
            if let Some(new_path_obj) = new_location.as_file_reference() {
                let path = this_file.path().as_ref().cloned();
                let new_path = new_path_obj.path().as_ref().cloned();
                if let (Some(path), Some(new_path)) = (path, new_path) {
                    let _ = activation.context.filesystem.copy(&path, &new_path, overwrite);
                }
            }
        }
    }
    Ok(Value::Undefined)
}

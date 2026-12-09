//! 🌱 Shares one vacant field list between typed defaults and bounded native backing seeds.

/// 🧩 Defines the complete default from fixed fields and one nested template.
/// Each initializer must be allocation-free, infallible and safe to abandon before the owner is complete.
macro_rules! vacant_seed {
    (
        $owner:ty;
        nested $nested:ident: $nested_type:ty = $nested_default:expr; $nested_seed:expr;
        $( $index:literal: $field:ident = $value:expr ),+ $(,)?
    ) => {
        impl Default for $owner {
            fn default() -> Self {
                Self { $nested: $nested_default, $( $field: $value, )+ }
            }
        }

        impl $owner {
            fn nested_seed_template() -> semio_framework_value_native_storage::NativeSeedTemplate<$nested_type> {
                $nested_seed
            }

            /// 🪴 Initializes the same resource-free default in bounded native field turns.
            pub fn seed_template() -> semio_framework_value_native_storage::NativeSeedTemplate<Self> {
                let fields = [$( stringify!($field), )+].len();
                let count = Self::nested_seed_template().part_count() + fields;
                unsafe {
                    semio_framework_value_native_storage::NativeSeedTemplate::fields("xlsx.worksheet-vacant-seed",count, Self::seed_size, Self::seed_write)
                }
            }

            unsafe fn seed_size(target: *mut std::mem::MaybeUninit<Self>, index: usize) -> Option<usize> {
                fn size<T>(_: *mut T) -> Option<usize> { Some(std::mem::size_of::<T>()) }
                let target = target.cast::<Self>();
                let nested = Self::nested_seed_template();
                let parts = nested.part_count();
                unsafe {
                    if index < parts {
                        return nested.part_size(std::ptr::addr_of_mut!((*target).$nested).cast(), index);
                    }
                    match index - parts {
                        $( $index => size(std::ptr::addr_of_mut!((*target).$field)), )+
                        _ => None,
                    }
                }
            }

            unsafe fn seed_write(target: *mut std::mem::MaybeUninit<Self>, index: usize) -> bool {
                let target = target.cast::<Self>();
                let nested = Self::nested_seed_template();
                let parts = nested.part_count();
                unsafe {
                    if index < parts {
                        return nested.write_part(std::ptr::addr_of_mut!((*target).$nested).cast(), index);
                    }
                    match index - parts {
                        $( $index => std::ptr::addr_of_mut!((*target).$field).write($value), )+
                        _ => return false,
                    }
                }
                true
            }
        }
    };
}

pub(crate) use vacant_seed;

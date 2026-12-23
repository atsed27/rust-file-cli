pub fn format_permissions(permission: u32) -> String {
    //own_permission
    let owner_read = permission & 0o400 != 0;
    let owner_write = permission & 0o200 != 0;
    let owner_execute = permission & 0o100 != 0;

    //group permission
    let group_read = permission & 0o040 != 0;
    let group_write = permission & 0o020 != 0;
    let group_execute = permission & 0o010 != 0;

    // Others permissions
    let others_read = permission & 0o004 != 0;
    let others_write = permission & 0o002 != 0;
    let others_execute = permission & 0o001 != 0;

    let owner = format!(
        "{}{}{}",
        if owner_read { 'r' } else { '-' },
        if owner_write { 'w' } else { '-' },
        if owner_execute { 'x' } else { '-' }
    );

    let group = format!(
        "{}{}{}",
        if group_read { 'r' } else { '-' },
        if group_write { 'w' } else { '-' },
        if group_execute { 'x' } else { '-' }
    );

    let others = format!(
        "{}{}{}",
        if others_read { 'r' } else { '-' },
        if others_write { 'w' } else { '-' },
        if others_execute { 'x' } else { '-' }
    );

    format!("{owner}{group}{others}")
}

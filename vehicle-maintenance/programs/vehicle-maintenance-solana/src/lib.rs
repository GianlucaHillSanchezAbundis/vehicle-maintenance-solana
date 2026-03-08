use anchor_lang::prelude::*;

declare_id!("5qEWG8HajkfDZF4Smk36JnFxLJjhc1bUHiLrQjNEmhcz");

#[program]
pub mod vehicle_maintenance_solana {
    use super::*;

    // CREATE
    pub fn registrar_mantenimiento(
        ctx: Context<RegistrarMantenimiento>,
        placa: String,
        descripcion: String,
        estado: String,
    ) -> Result<()> {

        let mantenimiento = &mut ctx.accounts.mantenimiento;

        mantenimiento.placa = placa;
        mantenimiento.descripcion = descripcion;
        mantenimiento.estado = estado;

        Ok(())
    }

    // READ
    pub fn ver_estado_mantenimiento(
        ctx: Context<VerEstadoMantenimiento>
    ) -> Result<()> {

        let mantenimiento = &ctx.accounts.mantenimiento;

        anchor_lang::solana_program::msg!("Vehiculo: {}", mantenimiento.placa);
        anchor_lang::solana_program::msg!("Descripcion: {}", mantenimiento.descripcion);
        anchor_lang::solana_program::msg!("Estado: {}", mantenimiento.estado);

        Ok(())
    }

    // UPDATE
    pub fn actualizar_mantenimiento(
        ctx: Context<ActualizarMantenimiento>,
        descripcion: String,
        estado: String
    ) -> Result<()> {

        let mantenimiento = &mut ctx.accounts.mantenimiento;

        mantenimiento.descripcion = descripcion;
        mantenimiento.estado = estado;

        Ok(())
    }

    // DELETE
    pub fn eliminar_mantenimiento(
        ctx: Context<EliminarMantenimiento>
    ) -> Result<()> {

        let mantenimiento = &mut ctx.accounts.mantenimiento;

        mantenimiento.descripcion = "".to_string();
        mantenimiento.estado = "Eliminado".to_string();

        Ok(())
    }
}

#[account]
pub struct Mantenimiento {
    pub placa: String,
    pub descripcion: String,
    pub estado: String,
}

#[derive(Accounts)]
pub struct RegistrarMantenimiento<'info> {

    #[account(init, payer = user, space = 8 + 4 + 20 + 4 + 100 + 4 + 20)]
    pub mantenimiento: Account<'info, Mantenimiento>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct VerEstadoMantenimiento<'info> {

    pub mantenimiento: Account<'info, Mantenimiento>,
}

#[derive(Accounts)]
pub struct ActualizarMantenimiento<'info> {

    #[account(mut)]
    pub mantenimiento: Account<'info, Mantenimiento>,
}

#[derive(Accounts)]
pub struct EliminarMantenimiento<'info> {

    #[account(mut)]
    pub mantenimiento: Account<'info, Mantenimiento>,
}
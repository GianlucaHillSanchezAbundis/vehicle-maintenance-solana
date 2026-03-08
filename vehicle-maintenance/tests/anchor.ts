import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { VehicleMaintenanceSolana } from "../target/types/vehicle_maintenance_solana";
import type { VehicleMaintenanceSolana } from "../target/types/vehicle_maintenance_solana";

describe("vehicle-maintenance-solana", () => {
  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.VehicleMaintenanceSolana as anchor.Program<VehicleMaintenanceSolana>;
  

  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.VehicleMaintenanceSolana as Program<VehicleMaintenanceSolana>;

  const mantenimiento = anchor.web3.Keypair.generate();

  it("CRUD mantenimiento", async () => {

    console.log("Creating maintenance...");

    await program.methods
      .registrarMantenimiento(
        "ABC123",
        "Cambio de aceite",
        "Pendiente"
      )
      .accounts({
        mantenimiento: mantenimiento.publicKey,
        user: provider.wallet.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([mantenimiento])
      .rpc();

    console.log("Maintenance created");


    console.log("Reading maintenance...");

    await program.methods
      .verEstadoMantenimiento()
      .accounts({
        mantenimiento: mantenimiento.publicKey,
      })
      .rpc();

    console.log("Maintenance read");


    console.log("Updating maintenance...");

    await program.methods
      .actualizarMantenimiento(
        "Cambio de aceite y filtro",
        "Completado"
      )
      .accounts({
        mantenimiento: mantenimiento.publicKey,
      })
      .rpc();

    console.log("Maintenance updated");


    console.log("Deleting maintenance...");

    await program.methods
      .eliminarMantenimiento()
      .accounts({
        mantenimiento: mantenimiento.publicKey,
      })
      .rpc();

    console.log("Maintenance deleted");

  });

});